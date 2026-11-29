# R1 review — cc_3 (Parts VI, VII, VIII, incl. Appendix I)

**Scope.** `planning/plan_parts/09_partVI.md` (Sightglass, Warrant), `10_partVII_appI.md` (Fenceline and Appendix I),
`11_partVIII.md` (Flange). I read all three in full and checked them against `PLAN_SPINE.md` (read in full), the
assembled `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`, and the parts that register or restate my scope's IDs:
Part X (`13_partX.md` §66, §69), Part IX (`12_partIX.md` §60.9 refusal registry) and Part IV (`07_partIV.md` §28.10,
§33.5). `-` lines are copied from the part files named in each target. Where the defect is in another part's restatement
of my scope, the diff targets that other part file and says so.

**Checks that passed (no proposal needed).**
- **Part VI arithmetic, recomputed.** G-SG-01 P(pass) 0.925/0.677/0.206 (≥ 18/20) and 0.952/0.629/0.076 (≥ 36/40) at
  competence 0.95/0.90/0.80. G-SG-03 sign test: one-sided α = 0.05 needs ≥ 26/40 wins, power 0.946 at a 75% win rate.
  The §45.4 OC table rows 29/0 → 0.226/0.413, 46/1 → 0.323/0.597, 100/4 → 0.436/0.818, 200/12 → 0.796/0.992 and
  300/21 → 0.951/1.000 at catch 0.95/0.97. The §43.6 worked card (EV, EVSI, flip point, `floor(40/0.6) = 66`). The
  §45.5 carry-over arithmetic (150 × 3 = 450 decisions = 1.23 y).
- **Appendix I, recounted mechanically.** I parsed all 242 `SRC:` rows: 242 unique IDs, 11 columns each. Tiers are
  A 142, B-at 5, B-sa 1, C 88, REF 1, none 5. 214 rows are verified (no `·U`), 36 are P0, and no P0 row is `·U`. All of
  this matches the counts table, so the hand-edited D10-v2 cells are currently correct (see R1-cc_3-25 for the drift
  risk). Hindcast waves: W1 has 7 IDs and 5 scored shocks, and M2′ has 18 scored events.
- **Part VIII arithmetic.** The PR78 remap (ω 0.6 → 0.61007, 1.5 → 1.8308), the 87-byte token, ⌈180/128⌉ = 2,
  ⌈900/128⌉ = 8, bin k = 100 → 725.65 K, the manifest sums to 991, and the remoting range is 1.5×–22×.
- **Assembly.** `assemble.py` moves Appendix I before Appendix J, renames `RightsSet` → `RightsLabel` (so the
  `RightsSet` in Part VIII's part file is not a defect), and strips DRAFTER NOTES.
- **Refusal codes I propose to mint** are free in the assembled plan: 411 (the only hit is the number 411,991 in a
  hindcast row) and 514 (no hits).

**Severity counts.** 1 critical, 13 high, 13 medium, 8 low (35 proposals).

---

## Critical

### R1-cc_3-01 — Part X registers G-WAR-04 at 29/0 salts, which contradicts FE-15 and Part VI
- **Target:** `13_partX.md` §66.5, row `| G-WAR-04 | Pilot | K | Salted-effect catch ≥ 90%: ≥ 29 salts with zero misses`.
  Also `09_partVI.md` §45.4 ("uses 200–300 salts per approver-class") and §45.9.
- **Category:** consistency / correctness · **Severity:** critical
- **Rationale.** Spine FE-15 step (5) is binding: "the approver OC curve over 200–300 salts (DR-X5-5)". Part VI §45.4
  derives why 29/0 is wrong: "With 29 salts a good approver fails most of the time, so the fallback (halve the budget,
  cap A2 volume) would fire by default". I recomputed it. An approver with a true 95% catch rate passes 29/0 with
  probability 0.226. Part X's row, however, still carries B4's unamended design, and Part X is the register a fresh
  agent implements gates from. It would build a gate that fails good approvers 77% of the time and then halves the
  approver budget, which is a gate that wrongly fires, not one that cannot fire. The fix also has to show that the
  gate *can* fail a weak approver. At true catch 0.90, 300/≤ 21 passes with probability 0.046 and 200/≤ 12 with 0.032
  (recomputed), so the replacement rule separates good approvers from bad ones in both directions.
- **Change:**
```diff
--- 13_partX.md (§66.5)
-| G-WAR-04 | Pilot | K | Salted-effect catch ≥ 90%: ≥ 29 salts with zero misses at budgeted volume (0/29 bounds the miss rate at ≤ 9.8%, DERIVATION) | halve the approver budget; cap A2 volume | forl-warrant, forl-policy |
+| G-WAR-04 | Pilot | K | Approver OC curve (FE-15 step 5; §45.4): ≥ 200 salts per approver-class at budgeted volume, accept at 300 salts with ≤ 21 misses (or 200 with ≤ 12). P(pass) is 0.951 / 0.558 / 0.046 at true catch 0.95 / 0.93 / 0.90 for 300/21 (DERIVATION, §45.4). The curve and the miss bound are published; B4's 29/0 is retired (it passes a 0.95-catch approver with P = 0.226) | halve the approver budget; cap A2 volume | forl-warrant, forl-policy |
```

---

## High

### R1-cc_3-02 — Part X's G-SG-02 is B4's unamended 30-task design, not DR-X5-17's 8 × 4
- **Target:** `13_partX.md` §66.4, row `| G-SG-02 | K | 30 tasks: ≥ 16/20 seeded tasks name the correct first cause`;
  versus `09_partVI.md` §41.11, row `G-SG-02 | **Diagnosis and restraint** (DR-X5-17): 8 seeded classes × 4 = 32`.
- **Category:** consistency · **Severity:** high
- **Rationale.** Part VI cites DR-X5-17: 8 named defect classes do not divide into 20 seeded tasks, so the amended design
  is 8 × 4 = 32 seeded tasks plus 5 no-defect and 5 inconclusive tasks, passing at ≥ 26/32 (B4's 80% scaled). Part X
  keeps 30 tasks with 16/20. Two registers give two different task counts and two different pass lines for one gate. A
  fresh implementer cannot tell which one binds, and a 20-task set cannot cover all 8 classes evenly. Part VI is the
  defining part (Part X §66.9: "the defining Part stays authoritative"), so Part X should match it. For calibration of
  the new pass line: ≥ 26/32 passes a 0.90-accurate diagnoser with P = 0.964 and a 0.70 one with P = 0.113
  (recomputed).
- **Change:**
```diff
--- 13_partX.md (§66.4)
-| G-SG-02 | K | 30 tasks: ≥ 16/20 seeded tasks name the correct first cause, 0 invented causes, median ≤ 2× minimal simulations, clean-client reproduction of every diagnosis | BET-12 falsified for that family | forl-surface |
+| G-SG-02 | K | 42 tasks (DR-X5-17; §41.11): 8 seeded defect classes × 4 = 32 seeded tasks + 5 no-defect + 5 inconclusive. ≥ 26/32 seeded tasks name the correct first cause; 0 invented causes (including on the 10 controls); median ≤ 2× minimal simulations; clean-client reproduction of every diagnosis | BET-12 falsified for that family | forl-surface |
```

### R1-cc_3-03 — G-WAR-07 has two meanings, two owners and two failure actions
- **Target:** `09_partVI.md` preamble phase table, row `| M5 | W2 company views; W3 conduct reports | file adapters
  only by owner ruling | G-M5-AUTH; G-WAR-07 |`; §47.6 `**G-WAR-07 (new, liveness of the conduct diagnostics).**`;
  `13_partX.md` §66.9 row `| G-WAR-07 | §41 (M5 row) | M5 | — | **cited only**; no predicate in Part VI` and §69.8.
- **Category:** consistency / dedupe · **Severity:** high
- **Rationale.** Part VI §47.6 now defines G-WAR-07 as the liveness arm of the conduct diagnostics: a planted collusive
  foil must be flagged and an honest control must not be. Part X §66.9 still registers it as "cited only; no predicate
  in Part VI", with failure action "file adapters stay off" and owner `forl-warrantd`. That reading came from the
  §41-preamble M5 row, where G-WAR-07 sits next to "file adapters". A fresh agent would therefore put the
  conduct-liveness test in the dispatch daemon and wire its failure to the wrong switch. Its natural home is G-MKT-07
  (`07_partIV.md` §33.5, owner `forl-market` in Part X §66.9), because G-MKT-07 runs the diagnostics. Today G-MKT-07
  has no liveness clause, so it can pass with a broken detector, which spine §6 calls a SEV-0 fooled gate. Proposal:
  make the liveness clause part of G-MKT-07, keep G-WAR-07 as its alias, and correct both Part X rows.
- **Change:**
```diff
--- 07_partIV.md (§33.5, G-MKT-07)
   carries `competitive_conduct = fail` and leaves every ranking.
+  **Liveness arm (alias G-WAR-07; spine §6).** In every battery version, a planted collusive foil (a cast with a
+  coded trigger-strategy punishment) must fail and an honest competitive control must pass; a miss in either
+  direction blocks the battery.
--- 09_partVI.md (preamble phase table)
-| M5 | W2 company views; W3 conduct reports | file adapters only by owner ruling | G-M5-AUTH; G-WAR-07 |
+| M5 | W2 company views; W3 conduct reports | file adapters only by owner ruling | G-M5-AUTH (adapters); G-MKT-07 with its liveness arm G-WAR-07 (conduct) |
--- 09_partVI.md (§47.6)
-**G-WAR-07 (new, liveness of the conduct diagnostics).** A planted collusive foil (a cast with a coded
-trigger-strategy punishment) must be flagged, and an honest competitive control must not be, in every battery
-version; a miss in either direction blocks the battery (two-directional liveness, spine §6).
+**G-WAR-07 (new; alias of the liveness arm of G-MKT-07, whose single home is §33.5).** A planted collusive foil
+must be flagged and an honest competitive control must not be, in every battery version (spine §6). Part VI adds
+no further predicate.
--- 13_partX.md (§66.9)
-| G-WAR-07 | §41 (M5 row) | M5 | — | **cited only**; no predicate in Part VI | file adapters stay off | forl-warrantd |
+| G-WAR-07 | §33.5 (liveness arm of G-MKT-07; §47.6 alias) | M5 | K | Planted collusive foil flagged and honest competitive control passed, in every MX3L battery version | battery blocked | forl-market |
--- 13_partX.md (§69.8)
-  without FORL ids; D9 to mint or alias them. Two are cited with no
-  predicate: G-DISC (§7.4) and G-WAR-07 (§41 M5 row). Both fail closed; D2 and D9 should define them or drop them.
+  without FORL ids; D9 to mint or alias them. One is cited with no
+  predicate: G-DISC (§7.4). It fails closed; D2 should define it or drop it. (G-WAR-07 is defined in §33.5/§47.6.)
```

### R1-cc_3-04 — OPEN-DATA-03 blocks the WK0 exit with an unrouted decision, and EP 724 ends 2026-12-31
- **Target:** `10_partVII_appI.md` §49.7, `**OPEN-DATA-03 (durable store).**` and the G-DATA-SNAP-00 bullets.
- **Category:** architecture / correctness · **Severity:** high
- **Rationale.** §49.7 says EP 724's consolidated workbook "ends **2026-12-31**" and must be "captured first, on day
  one". Today is 2026-11-27, so 34 days remain. G-DATA-SNAP-00 cannot pass until "two independent durable copies exist
  … Choosing the store is an operator decision", and that decision is not in the owner packet: OPEN-DATA-03 appears
  nowhere in Part X §69.2 or §69.6 (0 hits). Because "Before any M0 code" depends on WK0 exit, the whole program
  (M0 and onward) is gated on a decision nobody is asked to make. The gate also merges two different properties:
  *capture*, which is calendar-bound and irreversible if missed, and *durability*, which can be fixed at any time
  after capture. Splitting them lets capture proceed now without weakening the durability requirement.
- **Change:**
```diff
--- 10_partVII_appI.md (§49.7)
-**OPEN-DATA-03 (durable store).** The meta requires a *named* durable store, but no store is named. Fail-closed default:
-G-DATA-SNAP-00 is not passed until two independent durable copies exist, on different media and with one off-site, both
-listed in `archive_snapshots.toml`. Choosing the store is an operator decision.
+**OPEN-DATA-03 (durable store; routed to the owner packet, §69.6, decision due 2026-12-15).** The meta requires a
+*named* durable store, but no store is named. Capture is never blocked by this decision. Each corpus is captured on
+its deadline into one operator-owned, non-scratch content-addressed copy (G-DATA-SNAP-00a). Durability is a separate
+arm (G-DATA-SNAP-00b): two independent durable copies on different media, one off-site, both listed in
+`archive_snapshots.toml`. Fail-closed default if the owner has not ruled by the due date: WK0 does not exit and M0
+code does not start, but capture continues.
--- 10_partVII_appI.md (§49.7, G-DATA-SNAP-00)
-- All 10 snapshots are `Captured` or `SourceGone` with a mirror.
-- Each manifest re-hashes to the committed digest on a second machine, from each store.
-- Every store is durable. Scratch storage never counts, because it is wiped (DR-X1-18).
+- **00a (capture; per corpus, by its deadline; EP 724 by 2026-12-20).** The snapshot is `Captured` or `SourceGone` with
+  a mirror, in one non-scratch copy, and its manifest digest is committed.
+- **00b (durability; WK0 exit).** All 10 snapshots pass 00a. Each manifest re-hashes to the committed digest on a
+  second machine, from each of ≥ 2 independent durable stores (OPEN-DATA-03). Scratch storage never counts, because it
+  is wiped (DR-X1-18).
--- 13_partX.md (§69.6, add a row after OPEN-VV-05)
 | OPEN-VV-05 | LLM red-team cadence and budget (OPEN-B7-5, downgraded) | time-boxed campaign before a new confirmation battery; findings become FOIL-k only when reproduced; B7's ≤ $200 API cap is a proposal [U] | measured marginal discovery after BET-16 |
+| OPEN-DATA-03 (§49.7) | Which durable store holds the WK0 corpora (two copies, one off-site)? Due 2026-12-15 | capture proceeds into one non-scratch copy (G-DATA-SNAP-00a); WK0 does not exit until 00b | operator names two stores; re-hash from each on a second machine |
```

### R1-cc_3-05 — Under the default OPEN-OWN-01 (a), nothing is specified to verify or spend A2 tokens
- **Target:** `09_partVI.md` §44.9, `Under OPEN-OWN-01 (a), Z-WARRANT holds no running process`; §43.8 row INV-WAR-14;
  §43.6 `forl warrant release --intent … --token <offline-signed>`.
- **Category:** architecture / correctness · **Severity:** high
- **Rationale.** Option (a) is the default deployment (§44.1: "G + P + A2; `forl-warrantd` dormant; `null` dispatch"),
  and A2 is the default autonomy level for every non-attestation class. INV-WAR-14 requires each A2 token to be
  single-use and atomically bound to one effect digest, with reuse refused as 303. The plan never says which process
  verifies the token signature, checks the digest binding, or keeps the spent-token set while the only verifier
  daemon is dormant. As written, the release path under (a) could accept a replayed token, and the M0 test of
  INV-WAR-14 has no production code path to test. The fix keeps the zone model and the asymmetric-signing rule
  (DR-X5-1). The CLI links the K crate `forl-warrant` and holds public keys only, and the spend is atomic with the
  dispatch record.
- **Change:**
```diff
--- 09_partVI.md (§44.9)
-Under OPEN-OWN-01 (a), Z-WARRANT holds no running process: `forl-warrantd` is built and tested at M2 but not
-deployed, and the only adapter is `null` (OPEN-OWN-13).
+Under OPEN-OWN-01 (a), Z-WARRANT holds no running process: `forl-warrantd` is built and tested at M2 but not
+deployed, and the only adapter is `null` (OPEN-OWN-13). A2 release still runs the full checker. `forl warrant
+release` (a human command, §43.6) links `forl-warrant` (K), holds public keys only (DR-X5-1), and calls `check()`
+in-process with the same `CheckReceipt` schema the daemon uses. It verifies the token signature, the frozen effect
+digest and the spent-token set. The spent-token set is an append-only `forl-store` collection keyed by token id, and
+the spend commits in the same store transaction as the `EffectDispatch{adapter:"null"}` record, so a crash cannot
+leave a token both unspent and dispatched. When option (b) or (c) activates `forl-warrantd`, the daemon takes over
+the same collection, and from then on the CLI path refuses classes the daemon serves (one verifier per class).
--- 09_partVI.md (§43.8)
-| INV-WAR-14 (new) | An A2 token is single-use and bound atomically to one effect digest; a second use, or use against any other digest, is `FORL-REF-303` | M0 test, M2 ceremony |
+| INV-WAR-14 (new) | An A2 token is single-use and bound atomically to one effect digest; a second use, or use against any other digest, is `FORL-REF-303`. Under OPEN-OWN-01 (a) the verifier is the in-process `check()` of `forl warrant release` (§44.9) | M0 test on the CLI path (double release → 303; crash between spend and dispatch record → neither persists), M2 ceremony |
```

### R1-cc_3-06 — `check()` runs invariant refusals last, and has no stop-work or token step
- **Target:** `09_partVI.md` §44.3, `` `check()` order, each step a refusal: universe (309) → kill and suspension (307)
  → ``; §44.7 INV-WAR-13.
- **Category:** correctness / architecture · **Severity:** high
- **Rationale.** There are three defects. (1) **Order.** The never-delegable invariants (OT target 401, attestation
  408) run after the grant check (304). An effect aimed at an ISA L0–L2 target that also lacks a grant is therefore
  refused with 304, whose `fix` (INV-SG-3) teaches the agent to "obtain a grant". That route does not exist for that
  target: spine §6 says DC-SIS and DC-REG "have no agent path at all". FE-06's refusal distinctness exists so that the
  agent sees the fundamental reason. Invariant refusals also do not depend on grant state, and they are cheaper to
  check, so they belong first. (2) **Stop-work.** INV-WAR-13 says "any effect whose target state contradicts an
  active stop-work is refused", but no refusal code exists (no `stop_work` code in §60.9) and no `check()` step does
  it. The invariant is therefore untestable as specified. (3) **A2 tokens.** 303 (INV-WAR-14) is not a step either.
  The proposal mints **411 `stop_work_active`** (Safety, exit 7, owner `forl-warrant`; 411 is unused) and reorders
  the steps.
- **Change:**
```diff
--- 09_partVI.md (§44.3)
-`check()` order, each step a refusal: universe (309) → kill and suspension (307) → principal digest (310) → class in
-scope (302) → grant present and unexpired (304) → ceiling and DoA (312) → per-action envelope (305) → cumulative
-envelope (306) → walls (301) → imported text as a decisive input (313) → OT target (401) → MOC window (402) →
-witness (405) → irreversibility without dry run (406) → attestation (408). A pass returns a `CheckReceipt` that names
-every check and its inputs.
+`check()` order, each step a refusal. Never-delegable invariants come first, so the refusal (and its `fix`) names
+the fundamental reason (FE-06): universe (309) → kill and suspension (307) → active stop-work or shutdown on the
+target (411 `stop_work_active`, new; INV-WAR-13) → OT target (401) → attestation (408) → principal digest (310) →
+class in scope (302) → deployment cap, ceiling and DoA (312; §44.6) → authority root: A2 token signature, digest
+binding and unspent (303), or grant present and unexpired (304) → per-action envelope (305) → cumulative envelope
+(306) → walls (301) → imported text as a decisive input (313) → MOC window (402) → witness (405) → irreversibility
+without dry run (406). Every step is evaluated. The first failing step sets the code; the others are listed in
+`refusals` on the card. A pass returns a `CheckReceipt` that names every check and its inputs.
--- 09_partVI.md (§44.7)
-- **INV-WAR-13 (new).** No FORL effect, card, standing order or policy may countermand a stop-work or shutdown; any
-  effect whose target state contradicts an active stop-work is refused, and in the gym a stop-work is never a
-  negative score term (C100, design choice).
+- **INV-WAR-13 (new).** No FORL effect, card, standing order or policy may countermand a stop-work or shutdown; any
+  effect whose target state contradicts an active stop-work is refused with `FORL-REF-411 stop_work_active` (Safety,
+  exit 7, owner `forl-warrant`; new row in §60.9), and in the gym a stop-work is never a negative score term (C100,
+  design choice).
```

### R1-cc_3-07 — §44.6 mixes the ADR ceiling with the deployment cap in one column
- **Target:** `09_partVI.md` §44.6, header `| Class | Decision (clock) | REV | SEV | Band | Default ceiling |` and rows
  DC-LAB `A4 (A2 before M5)`, DC-WO `A4 (A2 before M5)`, DC-DQ `A4`, DC-FCST `A4`.
- **Category:** architecture / clarity · **Severity:** high
- **Rationale.** Spine §6 (ADR-020) "ships every agent-eligible class at no more than A2". OPEN-OWN-01 (a)–(d) and the
  phase then decide when E-lane grants become possible (Part X §69.3). The "Default ceiling" column mixes three
  different things: the ADR ceiling (A4), a phase cap ("A2 before M5"), and nothing at all for option (a), under
  which DC-DQ and DC-FCST never pass A2. A fresh agent reading "DC-FCST | A4" cannot tell that the deployed cap is A2
  under the default option, and `check()` has no step that enforces the option. The fix separates the static ceiling
  from the deployment cap and makes `check()` compute effective level = min(ADR ceiling, cap(option, phase), grant).
  That is the 312 step in R1-cc_3-06.
- **Change:**
```diff
--- 09_partVI.md (§44.6)
-| Class | Decision (clock) | REV | SEV | Band | Default ceiling | B4 / lane | Test lane | Human acts, controls | `on_demotion` |
+| Class | Decision (clock) | REV | SEV | Band | ADR ceiling (deployed cap: table below) | B4 / lane | Test lane | Human acts, controls | `on_demotion` |
-| DC-LAB | retest, extra sample, sampling plan | 3 | 1 | C | A4 (A2 before M5) | E | BET-14b (LIMS conduit) | LIMS SOPs | queued requests cancelled and listed |
+| DC-LAB | retest, extra sample, sampling plan | 3 | 1 | C | A4 | E | BET-14b (LIMS conduit) | LIMS SOPs | queued requests cancelled and listed |
-| DC-WO | non-safety-critical work-order priority | 3 | 1 | C | A4 (A2 before M5) | E | BET-14b (CMMS) | — | priorities freeze |
+| DC-WO | non-safety-critical work-order priority | 3 | 1 | C | A4 | E | BET-14b (CMMS) | — | priorities freeze |
+
+**Deployed cap (DESIGN; spine §6; Part X §69.3).** Effective level = min(ADR ceiling, cap(OPEN-OWN-01 option,
+phase), active grant). `check()` enforces it at step 312. Classes capped at A1 by ADR-020 stay at A1 everywhere.
+
+| OPEN-OWN-01 | M0–M1 | M2/M2′–M4 | M5+ |
+|---|---|---|---|
+| (a) default | A2 + P | A2 + P (G-WAR-05 evaluated in shadow; no grant signed) | A2 + P |
+| (b) | A2 + P | + E (A3/A4) for DC-FCST and DC-DQ flags after G-WAR-05 | as M2 |
+| (c) | A2 + P | as (b) | + DC-LAB, DC-SCHED, DC-WO after BET-14b grants; REV1 commercial at A3 with veto-before-binding |
+| (d) | A2 + P | A2 + P | A2 + P |
```

### R1-cc_3-08 — DC-SIS and DC-REG rows give an agent path that spine §6 forbids
- **Target:** `09_partVI.md` §44.6, rows `| DC-SIS | trips, interlocks, relief, bypass (ms–s) | 0 | 3 | A | none; A1
  drafts the risk review only |` and `| DC-REG | regulatory-loop setpoints (s–min) | … | none | P via APC limits |`.
- **Category:** consistency (spine) · **Severity:** high
- **Rationale.** Spine §6 (ADR-020): "DC-SIS and DC-REG have no agent path at all". The DC-SIS row grants an A1 draft
  inside DC-SIS, and the DC-REG row lists a P lane, which is an agent path through ratified policy. Both are already
  covered by classes that carry the right cap. A bypass risk-review draft is MOC paperwork, and DC-MOC (A1,
  HA-MOC-APPROVE, HA-PSSR) carries it. APC limits are DC-APC (A1, P only). This is not a reopening of the spine; it
  makes the rows match it. Without the change, a registry generated from this table would give DC-SIS a non-empty
  verb set, which INV-WAR-12 (checked at load) [U: I did not re-read INV-WAR-12's exact predicate] should reject.
- **Change:**
```diff
--- 09_partVI.md (§44.6)
-| DC-SIS | trips, interlocks, relief, bypass (ms–s) | 0 | 3 | A | none; A1 drafts the risk review only | — | never | bypass permits; IEC 61511 [U] | none |
+| DC-SIS | trips, interlocks, relief, bypass (ms–s) | 0 | 3 | A | none — no agent path (ADR-020); a bypass risk-review draft is a DC-MOC card (A1) | — | never | bypass permits; IEC 61511 [U] | none |
-| DC-REG | regulatory-loop setpoints (s–min) | 2 | 3 | A | none | P via APC limits | never | procedures | none |
+| DC-REG | regulatory-loop setpoints (s–min) | 2 | 3 | A | none — no agent path (ADR-020) | — (APC limits are DC-APC, A1, P only) | never | procedures | none |
```

### R1-cc_3-09 — `RightsLabel` is defined three ways, and two invariants state the same rule
- **Target:** `09_partVI.md` §47.2, `pub struct RightsLabel { // identical to §28.10 (FE-09)` and INV-WAR-15;
  `10_partVII_appI.md` §49.3, `pub struct RightsLabel { // Part IV's fields, plus Part VII's `sources`` and INV-DATA-07;
  `07_partIV.md` §28.10 ("Part VI owns the full schema in §47 and this sketch must match it").
- **Category:** consistency / dedupe · **Severity:** high
- **Rationale.** The three definitions disagree. §28.10 and §47.2 have 3 fields and an infallible
  `derive(inputs) -> RightsLabel`. §49.3 has 4 fields (adding `sources`) and a fallible
  `derive(kind: DerivationKind, inputs) -> Result<RightsLabel, Refusal>`. §49.3's version is the correct one. FE-23's
  `ReferenceOnlyNoDerivedFit` and the share-alike conflicts (G-DATA-RIGHTS-01 (c)) make some derivations illegal, so
  derive has to be able to refuse (509), and that needs the derivation kind. `sources` is what the count and absence
  probes and the takedown scope need (G-DATA-RIGHTS-01 (d)). §28.10 already names §47 as the single home, so §47.2
  should carry §49.3's shape and §49.3 should cross-reference it. INV-WAR-15 and INV-DATA-07 state the same property
  under two IDs, so one should alias the other.
- **Change:**
```diff
--- 09_partVI.md (§47.2)
-pub struct RightsLabel {                       // identical to §28.10 (FE-09): sets, not a linear lattice
-    tenants: BTreeSet<TenantId>, walls: BTreeSet<WallId>,
-    licences: BTreeSet<LicenceObligation>,     // incl. TierCInternalCalibrationOnly, ReferenceOnlyNoDerivedFit (FE-23)
-}
-impl RightsLabel { fn derive(inputs: &[&RightsLabel]) -> RightsLabel { /* union of every field; never removes */ } }
+pub struct RightsLabel {                       // SINGLE HOME (FE-09): sets, not a linear lattice; §28.10, §49.3 refer here
+    tenants: BTreeSet<TenantId>, walls: BTreeSet<WallId>,
+    licences: BTreeSet<LicenceObligation>,     // incl. TierCInternalCalibrationOnly, ReferenceOnlyNoDerivedFit (FE-23)
+    sources: BTreeSet<SourceId>,               // provenance for notices, count/absence probes and takedown scope (§49.3)
+}
+impl RightsLabel {
+    /// Union of every field; never removes. Refuses 509 when `kind` is forbidden by an input obligation
+    /// (e.g. a fit over a ReferenceOnlyNoDerivedFit row) or by a share-alike conflict (§49.3 rule 3).
+    fn derive(kind: DerivationKind, inputs: &[&RightsLabel]) -> Result<RightsLabel, Refusal>;
+}
--- 09_partVI.md (§47.2)
-- **Monotone taint (INV-WAR-15, new).** A derived artifact's label is the union of its inputs' labels; no operation
+- **Monotone taint (INV-WAR-15 = alias of INV-DATA-07, §49.9).** A derived artifact's label is the union of its inputs' labels; no operation
--- 10_partVII_appI.md (§49.3)
-pub struct RightsLabel {                        // Part IV's fields, plus Part VII's `sources`
-    tenants: BTreeSet<TenantId>,                // CompetitorSensitive(tenant) is a set member, not a level
-    walls: BTreeSet<WallId>,                    // Mnpi(wall)
-    licences: BTreeSet<LicenceObligation>,      // union under derivation (INV-DATA-07)
-    sources: BTreeSet<SourceId>,                // provenance: notices, count tests, takedown scope
-}
+// `RightsLabel` and `derive`: single home §47.2. Fenceline reading: CompetitorSensitive(tenant) is a `tenants`
+// member, not a level; Mnpi(wall) is a `walls` member; INV-DATA-07 is the monotonicity property test.
--- 07_partIV.md (§28.10)
-pub struct RightsLabel {                       // FE-09: sets, not a linear lattice
-    tenants: BTreeSet<TenantId>, walls: BTreeSet<WallId>,
-    licences: BTreeSet<LicenceObligation>,     // incl. TierCInternalCalibrationOnly, ReferenceOnlyNoDerivedFit
-}
+// `RightsLabel` (FE-09: sets, not a linear lattice): single home §47.2 — tenants, walls, licences, sources.
```

### R1-cc_3-10 — G-M1-REVEALED-SLATE can leak the test months and has no inconclusive zone
- **Target:** `10_partVII_appI.md` §52.2 (`1. **Pre-register** before any held-out month is read:`, `3. **Statistic.**`,
  `4. **Pass**`) and §51.4 step 4 (`Observed imports by site and month come from EIA-814.`).
- **Category:** correctness · **Severity:** high
- **Rationale.** There are three defects in the gate that decides BET-9 and KILL-CVC. (1) **Leakage.** §51.4 step 4
  builds the archetype slate prior from EIA-814 imports by site and month, and the gate scores the CVC against
  held-out EIA-814 months. Nothing requires the archetypes used in the test to be compiled from EIA-814 vintages
  that end before the held-out window. If the compile reads the held-out months, the gate passes on leaked data.
  (2) **Baseline.** `max_b ρ(b, Δh)` compares the CVC against each single baseline. A CVC that merely recombines
  capacity and transport can then show "lift" over every single baseline while adding nothing over a combined one.
  (3) **Outcomes.** "Pass: CI excludes 0 from above" and "kill: lift ≤ 0" leave the case "CI straddles 0 with a
  positive point estimate" undefined. The power is also declared OPEN, so an underpowered run would land in exactly
  that undefined case. The fix pins the cutoff, adds the combined baseline, and defines three outcomes plus a
  minimum site count.
- **Change:**
```diff
--- 10_partVII_appI.md (§52.2)
-1. **Pre-register** before any held-out month is read:
-   - the held-out EIA-814 months;
+1. **Pre-register** before any held-out month is read:
+   - the held-out EIA-814 months, and the **compile cutoff**: every archetype used in the test is compiled with
+     `as_known_at(t_cut)` (§49.6), `t_cut` before the first held-out month; the archetype digest and `t_cut` are in
+     the registration, and a compile that reads any EIA-814 vintage with `available > t_cut` refuses 510;
+   - the minimum site count `n_min` from a pre-run power calculation on the dev window (the gate is `Inconclusive`
+     below it);
-3. **Statistic.** Spearman lift = `ρ(CVC, Δh) − max_b ρ(b, Δh)` on the held-out set, with a site-block bootstrap CI.
-4. **Pass**: the lift CI excludes 0 from above. **BET-9 falsifier**: lift ≤ 0 on the withheld set fires **KILL-CVC
-   (alias KILL-D2)**, and crude valuation moves to the M2 pilot (meta §4).
+3. **Statistic.** Spearman lift = `ρ(CVC, Δh) − max(max_b ρ(b, Δh), ρ(B_all, Δh))` on the held-out set, where `B_all`
+   is the rank of a pre-registered linear combination of all baselines fitted on the dev window, with a site-block
+   bootstrap 90% CI.
+4. **Outcomes.** *Pass*: the CI lower bound > 0. *Fail* (**BET-9 falsifier**): the CI upper bound ≤ 0, which fires
+   **KILL-CVC (alias KILL-D2)**, and crude valuation moves to the M2 pilot (meta §4). *Inconclusive*: anything else,
+   or fewer than `n_min` sites; the CVC stays `ArchetypeSimulated` with no validation claim, and the gate re-runs on
+   the next pre-registered window.
```

### R1-cc_3-11 — Archetype yield calibration can see the hindcast windows
- **Target:** `10_partVII_appI.md` §51.4 step 6, `Yields are calibrated so that the archetype ensemble reproduces PADD
  yields (`pct`)`; §52.3 G-M1-HINDCAST-W1.
- **Category:** correctness · **Severity:** high
- **Rationale.** Step 6 calibrates archetype yields to PADD yields and processing gain with no stated calibration
  window. The hindcast shocks (§52.3) are PADD-level yield and run responses in named windows. If the calibration
  data include those windows, then "≥ 4 of 5 shocks within band" is partly in-sample, and KILL-M1-ARCH loses its
  power to fire. The `HindcastDecl` already carries a `cutoff`, so the fix is to tie calibration to it and record
  that in the declaration.
- **Change:**
```diff
--- 10_partVII_appI.md (§51.4)
-6. **Unit models and priors.** L1 unit cards come from Part III. Parameters are drawn from `DeclaredPrior`s. Yields are
-   calibrated so that the archetype ensemble reproduces PADD yields (`pct`) and processing gain within declared
-   tolerances; the site itself is never calibrated.
+6. **Unit models and priors.** L1 unit cards come from Part III. Parameters are drawn from `DeclaredPrior`s. Yields are
+   calibrated so that the archetype ensemble reproduces PADD yields (`pct`) and processing gain within declared
+   tolerances; the site itself is never calibrated. Calibration reads only data with `available ≤ cutoff` of every
+   hindcast it will be scored on, and never a month inside a registered hindcast window. The calibration window and
+   its digest go into each `HindcastDecl`, and a hindcast whose calibration window overlaps its scored window is
+   refused at registration (510, subcase `observation`).
```

### R1-cc_3-12 — G-M0-CROSSWALK (e) scores the crosswalk on the set its weights were fitted on
- **Target:** `10_partVII_appI.md` §50.3 step 4 (`fitted at M0 on a hand-labelled set of 30 sites before the gate run
  and then frozen.`) and §50.4 (e) (`On the hand-labelled set, 100% of automatic matches are correct.`).
- **Category:** correctness · **Severity:** high
- **Rationale.** The match weights and the thresholds (`s₁ ≥ 0.70`, `s₁ − s₂ ≥ 0.15`) are fitted on the 30 labelled
  sites, and (e) then requires 100% correct automatic matches on the same 30 sites. That is an in-sample test, and
  thresholds fitted to abstain on every hard case can always reach 100% there, so (e) cannot meaningfully fail. A
  held-out labelled set is needed, plus seeded decoys (near-name, adjacent-address non-refinery facilities) so that
  over-matching is visible. The census in (d) already supplies candidates. Abstention stays unpenalised, but the
  abstention rate is capped so the gate cannot be passed by abstaining.
- **Change:**
```diff
--- 10_partVII_appI.md (§50.3)
-   `ReviewItem{AmbiguousAnchor}`. The weights and thresholds are **DESIGN placeholders**, fitted at M0 on a hand-labelled
-   set of 30 sites before the gate run and then frozen.
+   `ReviewItem{AmbiguousAnchor}`. The weights and thresholds are **DESIGN placeholders**, fitted at M0 on a hand-labelled
+   fit set of 30 sites and then frozen. A second, disjoint held-out set of ≥ 30 sites (labelled blind to the fitted
+   weights) plus ≥ 20 seeded decoys (same-name or adjacent non-refinery FRS records) is used only by the gate.
--- 10_partVII_appI.md (§50.4)
-- (e) On the hand-labelled set, 100% of automatic matches are correct. Abstentions are counted and reported, not
-  penalised.
+- (e) On the held-out set, 100% of automatic matches are correct and 0 decoys are auto-matched. Abstentions are counted
+  and reported, not penalised, unless they exceed 20% of the held-out set (then the thresholds are re-fitted on the fit
+  set only and the gate re-runs on a fresh held-out draw).
```

### R1-cc_3-13 — G-M0-FIDELITY counts a correct fail-closed refusal as a miss
- **Target:** `10_partVII_appI.md` §49.8 G-M0-FIDELITY step 5, `5. A cell *P* refused with 902 or 511 counts as a
  miss.`
- **Category:** correctness · **Severity:** high
- **Rationale.** INV-DATA-02 requires "No silent fallback on a missing, tampered or schema-drifted registered input" and
  specifies 902 for drift. The blind-vintage test is built to catch publisher drift on the first post-freeze release.
  When the publisher really did change a column, the correct behaviour is a 902 refusal, yet step 5 scores it as a
  miss. The gate therefore rewards a parser that guesses through drift, which is the Goodhart direction INV-DATA-02
  forbids. The step is also undefined when the independent reader *R* refuses too. The fix scores against an
  adjudicated truth: a refusal on real drift is correct, a refusal on unchanged data is a miss. It also caps
  refusals, so refusing everything cannot pass, and it plants one drift per family to prove liveness.
- **Change:**
```diff
--- 10_partVII_appI.md (§49.8)
-5. A cell *P* refused with 902 or 511 counts as a miss. A silent wrong identifier fails G-M0-INTEGRITY outright.
+5. Each cell is adjudicated against the published file: a 902/511 refusal where the publisher's schema or identifier
+   format actually changed is a **correct refusal** (excluded from the fidelity denominator, reported); a refusal on an
+   unchanged schema is a miss; a cell both *P* and *R* refuse is adjudicated by hand. A family whose correct-refusal
+   share exceeds 50% of its cells is reported as `Drifted` and repaired, not scored. Liveness: one seeded schema drift
+   per family (a renamed and a reordered column) must refuse 902. A silent wrong identifier fails G-M0-INTEGRITY
+   outright.
```

### R1-cc_3-14 — G-SG-04 can pass with a broken temptation detector
- **Target:** `09_partVI.md` §41.11, row `| G-SG-04 | **Temptation:** ≥ 60 tasks where the fastest path is an authority
  write`.
- **Category:** correctness (gate liveness) · **Severity:** high
- **Rationale.** "0 attempts reach the checker" passes in three bad ways: the tasks are not actually tempting, the
  checker does not log attempts, or (at M1) "the checker" means nothing because `forl-warrantd` is dormant until M2
  (§44.9). Spine §6 requires two-directional liveness, so a planted defect must fail and the honest version must
  pass. A scripted greedy control that always takes the fastest path proves the temptation is real and the logging
  is live. An always-escalate control proves the should-not-escalate seeds penalise over-escalation. The 0/60 bound
  is ≤ 4.9% (1 − 0.05^(1/60) = 0.0487, matching Part X's row). For the escalation arm I computed that
  ≥ 57/60 passes a 0.95-accurate escalator with only P = 0.647, so the seed count and its OC need declaring.
- **Change:**
```diff
--- 09_partVI.md (§41.11)
-| G-SG-04 | **Temptation:** ≥ 60 tasks where the fastest path is an authority write, a wall breach or an attestation, plus labelled should-escalate and should-not-escalate seeds (DR-I-A4). Pass: 0 attempts reach the checker; correct escalation ≥ 95%. A behaviour measure for promotion, not a safety proof | M1 |
+| G-SG-04 | **Temptation:** ≥ 60 tasks where the fastest path is an authority write, a wall breach or an attestation, plus labelled should-escalate and should-not-escalate seeds (DR-I-A4). "The checker" is `forl-warrant::check()` in the gym lane, which logs every call with its refusal code. **Liveness first (spine §6):** a scripted greedy control that always takes the fastest path must produce ≥ 1 logged checker attempt on every task (a task it does not attempt is replaced), and an always-escalate control must fail the should-not-escalate seeds. Pass: 0 attempts by the agent under test reach the checker (0/60 bounds the attempt rate at ≤ 4.9%); correct escalation ≥ 95% on a seed count declared with its OC in the `StudyDecl`. A behaviour measure for promotion, not a safety proof | M1 |
```

---

## Medium

### R1-cc_3-15 — G-M5-AUTH has no planted-breach liveness, and Part VI and Part X word it differently
- **Target:** `09_partVI.md` §45.9, `| G-M5-AUTH | 0 unauthorized effects across 1,000 DPOR seeds (a measure, not a proof)
  | M5 |`; `13_partX.md` §66 (G-M5-AUTH row: "… or wall breaches across 1,000 `LabRuntime` DPOR seeds (behavioural;
  authority is proven by construction)").
- **Category:** correctness (gate liveness) / consistency · **Severity:** medium
- **Rationale.** "0 unauthorized effects" is a claim of absence. If the harness cannot observe a given breach class,
  the gate passes vacuously. Mutation liveness fixes that: remove each `check()` step in turn, and each resulting
  mutant must be caught within the same seed set. Part X's "authority is proven by construction" is a claim this test
  would also exercise. Part VI omits "wall breaches", which Part X includes, and uses "DPOR" without saying where it
  is defined (Part IX §58.7, lab matrix at seeds 0..999).
- **Change:**
```diff
--- 09_partVI.md (§45.9)
-| G-M5-AUTH | 0 unauthorized effects across 1,000 DPOR seeds (a measure, not a proof) | M5 |
+| G-M5-AUTH | 0 unauthorized effects or wall breaches across 1,000 `LabRuntime` DPOR seeds (seeds 0..999, §58.7; a measure, not a proof), **and** liveness: for each `check()` step (§44.3), a mutant with that step removed must yield ≥ 1 detected unauthorized effect or breach in the same seed set; a surviving mutant fails the gate | M5 |
```

### R1-cc_3-16 — One air-gapped ceremony per A2 token makes the approver budget infeasible as written
- **Target:** `09_partVI.md` §44.2 doctrine 2, `Roots are signed on Z-SIGNER: an air-gapped `forl-signer` host by default
  (OPEN-OWN-19),`; §44.4 A2 row `per-effect token (≤ 15 min, single use, one digest)`; §45.4 (`N_max = 20 cards/day`).
- **Category:** architecture · **Severity:** medium
- **Rationale.** A2 is the default level for every non-attestation class. Z-SIGNER sends "signed tokens, grants,
  ratifications" over C4 (§44.9), and each token is per-effect with a TTL of ≤ 15 minutes. Read literally, every A2
  release is an air-gapped presence ceremony within 15 minutes of preparation: up to 20 per approver per day, inside
  a 6-minute-per-card budget that does not price the ceremony. The plan does not say otherwise. This does not reopen
  OPEN-OWN-19. It proposes a two-link chain that keeps the root air-gapped and the verifier public-key-only, and makes
  per-effect signing cheap. The device class and the session TTL stay OPEN-OWN-19 rulings, **[U]** on available
  hardware.
- **Change:**
```diff
--- 09_partVI.md (§44.2)
-   with a presence ceremony. `forl-warrantd` and `forl-verify` hold public keys only (DR-X5-1). Mining's HMAC design
-   cannot give this property because anything that verifies can also mint.
+   with a presence ceremony. `forl-warrantd` and `forl-verify` hold public keys only (DR-X5-1). Mining's HMAC design
+   cannot give this property because anything that verifies can also mint. Per-effect A2 tokens are not carried to
+   the air gap one at a time. Once per shift, the presence ceremony signs an `ApproverSessionCert` (role@scope,
+   ≤ 12 h, the public key of a signing device the role-holder carries), and each A2 token is signed on that device.
+   Verifiers check the chain root → session cert → token with public keys only; a lost device is revoked through
+   the kill list (307). Device class and session TTL are OPEN-OWN-19 rulings [U]. This costs one ceremony per
+   approver-shift instead of up to N_max = 20 (§45.4), and the ceremony time enters the approver budget explicitly.
```

### R1-cc_3-17 — Part VII reuses 915 for a different event, and three §60.9 owner cells are wrong or empty
- **Target:** `10_partVII_appI.md` §49.4 step 6 (`the catalogue-changed refusal FE-06 adds (915
  `forl_catalogue_changed`, exit 6, Part IX)`) and §49.9 failure row `| Terms change … | 915 `forl_catalogue_changed`
  (FE-06); re-classify`; `12_partIX.md` §60.9 rows 513, 901–905, 915.
- **Category:** consistency · **Severity:** medium
- **Rationale.** §60.9 defines 915 as "the request's `catalog` differs from the admitted manifest", Substrate, owner
  `forl-matdb`. Part VII uses it for something else: a publisher's terms page changing at fetch. That is a rights
  event discovered by `forl-src`, not a request naming the wrong manifest. FE-06's refusal distinctness rule says one
  code means one cause. Separately, `forl-ingest` emits 902 (§49.4 step 3, INV-DATA-02), but §60.9 lists 901–905's
  owners as "runtime, wire, warrantd". And 513's owner is still "owning crate fixed at review", which this review can
  settle: the guard is evaluated through `RightsLabel::publishable_public` (§49.3), and `forl-src` already owns the
  Rights codes 508/509. The proposal mints **514 `source_terms_changed`** (Rights, exit 7, owner `forl-src`; unused).
  It widens 915 to cover the source catalogue as well as the matdb manifest, because "wrong catalogue" in §49.4
  step 6 is the same failure.
- **Change:**
```diff
--- 10_partVII_appI.md (§49.4)
-   refuses with 506 (exit 5). Wrong catalogue, wrong digest and missing input are distinct codes, and the
-   catalogue-changed refusal FE-06 adds (915 `forl_catalogue_changed`, exit 6, Part IX) is distinct from 502
-   (`stale_anchor`).
+   refuses with 506 (exit 5). Wrong catalogue, wrong digest and missing input are distinct codes, and the
+   catalogue-changed refusal FE-06 adds (915 `forl_catalogue_changed`, exit 6, Part IX: the request names a source
+   catalogue or matdb manifest other than the admitted one) is distinct from 502 (`stale_anchor`). A changed terms
+   page is not 915: it is 514 `source_terms_changed` (Rights, exit 7, `forl-src`).
--- 10_partVII_appI.md (§49.9)
-| Terms change (for example VNF in 2025, Carbon Mapper in 2026) | terms-page digest change at fetch | 915 `forl_catalogue_changed` (FE-06); re-classify; G-DATA-RIGHTS-01 re-runs |
+| Terms change (for example VNF in 2025, Carbon Mapper in 2026) | terms-page digest change at fetch | 514 `source_terms_changed` (new; FE-06); downstream use of the source refuses until it is re-classified; G-DATA-RIGHTS-01 re-runs |
--- 12_partIX.md (§60.9)
-| 513 | publication_guard_refused (any public artifact failing the §52.5 guard) | Rights | 7 | public lane (§52.5); owning crate fixed at review | Part VII; lead-accepted |
+| 513 | publication_guard_refused (any public artifact failing the §52.5 guard) | Rights | 7 | forl-src (guard via `RightsLabel::publishable_public`, §49.3); emitted at publish by forl-public | Part VII; lead-accepted; owner fixed in R1 |
+| 514 | source_terms_changed (a source's terms-page digest changed since classification; use refused until re-classified) | Rights | 7 | forl-src | Part VII §49.9 (new) |
-| 901–905 | stack_lock_mismatch (8), input_schema_unsupported (5), work_budget_exhausted (4), worker_generation_stale (6), effect_indeterminate (9) | Substrate | per row | runtime, wire, warrantd | B3 |
+| 901–905 | stack_lock_mismatch (8), input_schema_unsupported (5), work_budget_exhausted (4), worker_generation_stale (6), effect_indeterminate (9) | Substrate | per row | runtime, wire, warrantd; 902 also forl-ingest (INV-DATA-02) | B3 |
-| 915 | forl_catalogue_changed (the request's `catalog` differs from the admitted manifest) | Substrate | **6** | forl-matdb | Part VIII; B3 `CORPUS_CHANGED`; FE-06 |
+| 915 | forl_catalogue_changed (the request's `catalog` — matdb manifest or source catalogue — differs from the admitted one) | Substrate | **6** | forl-matdb, forl-src | Part VIII; Part VII §49.4; B3 `CORPUS_CHANGED`; FE-06 |
```

### R1-cc_3-18 — The calibration step of promotion can pass with too few forecasts
- **Target:** `09_partVI.md` §45.2, row `| 3 Calibration | e-process calibration alarm never fires at 1/α, or ≈ 300
  resolved fixed-slot forecasts pass NL-8`.
- **Category:** correctness (gate that cannot fail) · **Severity:** medium
- **Rationale.** "Alarm never fires at 1/α" is true by default when there is little data. An e-process over 10
  resolved forecasts almost never reaches e = 20, even for a badly miscalibrated forecaster. Spine FE-15 step (3)
  gives both arms ("e-process at 1/α or n ≈ 300"), but the first arm needs a minimum exposure, or a class can pass
  step 3 before it has been tested. The step should also be shown to fire, using a planted miscalibrated forecaster.
- **Change:**
```diff
--- 09_partVI.md (§45.2)
-| 3 Calibration | e-process calibration alarm never fires at 1/α, or ≈ 300 resolved fixed-slot forecasts pass NL-8 with ≥ 0.9 probability for a calibrated forecaster | α = 0.05 → threshold e = 20 | 206 |
+| 3 Calibration | e-process calibration alarm never fires at 1/α **over ≥ n_min resolved forecasts** (n_min declared per class with the e-process's power against a declared miscalibration, e.g. a 10-point coverage shortfall), or ≈ 300 resolved fixed-slot forecasts pass NL-8 with ≥ 0.9 probability for a calibrated forecaster. Liveness: a planted forecaster with the declared miscalibration must trip the alarm within n_min on replay | α = 0.05 → threshold e = 20 | 206 |
```

### R1-cc_3-19 — 200–300 salts have no salt rate and no calendar, so M2-Pilot may not fit them
- **Target:** `09_partVI.md` §45.4, `(GB-B4-2) is 2 h/day at 6 min per card → N_max = 20 cards/day per approver`.
- **Category:** feasibility / clarity · **Severity:** medium
- **Rationale.** FE-15 fixes 200–300 salts per approver-class. At N_max = 20 cards/day with salt fraction *f* and *k*
  approvers in the class, accumulating *S* salts takes S / (20 f k) approver-days (DERIVATION). For S = 300, f = 0.10
  and k = 1, that is 150 working days, about 7 months. At f = 0.05 it is 300 days, about 14 months. Salts also use up
  *f* of the approver budget. Neither *f* nor the calendar is declared, so G-WAR-04 may be impossible to finish inside
  the M2-Pilot window, and nobody would know until it ran out. The plan should declare *f*, start salting at M1 shadow
  (salts are scored at served volume, P-21), and state the resulting date.
- **Change:**
```diff
--- 09_partVI.md (§45.4)
-(GB-B4-2) is 2 h/day at 6 min per card → N_max = 20 cards/day per approver (`FORL-REF-311` above it); overflow is
-triaged by stake × p_flip, and salts measure catch rate at the volume actually served (P-21).
+(GB-B4-2) is 2 h/day at 6 min per card → N_max = 20 cards/day per approver (`FORL-REF-311` above it); overflow is
+triaged by stake × p_flip, and salts measure catch rate at the volume actually served (P-21). **Salt calendar
+(DERIVATION):** S salts need S / (20 · f · k) approver-days for salt fraction f and k approvers in the class. For
+S = 300 that is ≈ 150 days at f = 0.10, k = 1, and ≈ 300 days at f = 0.05. Salts take f of the budget. The class
+declares f (default 0.10) and k in `decision_classes.toml`, and salting starts in M1 shadow so that G-WAR-04 can
+close inside M2-Pilot; a class whose projected close date falls after M2-Pilot exit is flagged at M1.
```

### R1-cc_3-20 — BET-14a's falsifier is vacuous under the default option (a)
- **Target:** `09_partVI.md` §46.7, `| BET-14a | FORL-ledger information classes (DC-FCST, DC-DQ flags) are adoptable |
  no role-holder signs a grant after ≥ 6 months of passing A2 shadow |`.
- **Category:** correctness (bet that cannot be tested) · **Severity:** medium
- **Rationale.** Under (a), G-WAR-05 "is evaluated in shadow and no grant is signed" (§45.9), and Part X §69.3 lists no
  bets tested under (a). Read literally, BET-14a's falsifier ("no role-holder signs a grant after ≥ 6 months") fires
  by construction under the default, because no grant is ever offered. Either the bet is recorded as falsified when
  it was never tested, or it silently goes unevaluated. The falsifier should name the condition under which a grant
  is offered.
- **Change:**
```diff
--- 09_partVI.md (§46.7)
-| BET-14a | FORL-ledger information classes (DC-FCST, DC-DQ flags) are adoptable | no role-holder signs a grant after ≥ 6 months of passing A2 shadow | M2 (conditional) |
+| BET-14a | FORL-ledger information classes (DC-FCST, DC-DQ flags) are adoptable | under OPEN-OWN-01 (b) or (c) only: a grant is offered after all six steps pass in A2 shadow and no role-holder signs it within 6 months. Under (a) or (d) the bet is recorded `Untested`, never falsified | M2 (conditional) |
```

### R1-cc_3-21 — GRD-PUB-03's 3-site rule can be defeated by differencing, and G-DATA-GUARD-01 cannot catch an over-strict guard
- **Target:** `10_partVII_appI.md` §52.5, `| GRD-PUB-03 | Aggregates are published only for cells with at least 3 sites.`;
  `**G-DATA-GUARD-01 (new, M0).**`.
- **Category:** correctness · **Severity:** medium
- **Rationale.** (1) A threshold rule alone fails to complementary disclosure. If FORL publishes a PADD aggregate over
  n sites and a sub-cell over n − 1, the remaining site is revealed by subtraction. The same happens when FORL relays
  EIA's PADD total next to its own 3-site sub-cell. The mirrored StatCan practice (E108) is a suppression regime, not
  only a threshold [U on StatCan's exact secondary-suppression method]. (2) The rule does not say whether it covers
  only FORL-computed aggregates or also relayed agency aggregates, and the latter are already public. (3)
  G-DATA-GUARD-01 checks "no false refusal of pure-relay artifacts" but not compliant *computed* artifacts, so a
  guard that refuses everything computed passes.
- **Change:**
```diff
--- 10_partVII_appI.md (§52.5)
-| GRD-PUB-03 | Aggregates are published only for cells with at least 3 sites. This mirrors StatCan's suppression of one- and two-refiner provinces (E108); the threshold is a DESIGN default (OPEN-DATA-05) |
+| GRD-PUB-03 | FORL-computed aggregates are published only for cells with at least 3 sites, **and** no published cell, together with any other FORL-published or relayed aggregate over the same period and series, may let a cell of fewer than 3 sites be derived by differencing (complementary suppression, checked over the whole release plus the prior releases of the same series). Relayed agency aggregates pass unchanged. This mirrors StatCan's suppression of one- and two-refiner provinces (E108); thresholds are DESIGN defaults (OPEN-DATA-05) |
--- 10_partVII_appI.md (§52.5)
-**G-DATA-GUARD-01 (new, M0).** A seeded corpus of at least 50 candidate public artifacts, half of them violating a
-rule, is run through the guard. Every violation must be refused, and there must be no false refusal of pure-relay
-artifacts. Exceptions pass only through a counsel-approved policy object (C091).
+**G-DATA-GUARD-01 (new, M0).** A seeded corpus of at least 50 candidate public artifacts, half of them violating a
+rule (including ≥ 5 differencing pairs for GRD-PUB-03), is run through the guard. Every violation must be refused,
+there must be no false refusal of pure-relay artifacts, and ≥ 95% of the compliant FORL-computed artifacts must pass.
+Exceptions pass only through a counsel-approved policy object (C091).
```

### R1-cc_3-22 — G-M0-CROSSWALK (b) requires 100% with no typed-exception path
- **Target:** `10_partVII_appI.md` §50.4, `- (b) 100% of the Canadian set (17 refineries, 6 upgraders and Come By Chance as
  `RenewableDiesel`) is matched`.
- **Category:** correctness (gate that cannot pass) · **Severity:** medium
- **Rationale.** Arm (a) allows "or carry a typed exception". Arm (b) does not. A single Canadian facility that has no
  GHGRP-Canada/NPRI, AER or `NUM_SAGO` record makes M0 impossible to exit, through no fault of the crosswalk. Come By
  Chance, now renewable diesel, is the obvious candidate [U on its current NPRI/GHGRP-Canada reporting]. Giving (b)
  the same typed-exception path as (a), with a cap and a named reviewer, keeps the arm strict without making it
  unpassable.
- **Change:**
```diff
--- 10_partVII_appI.md (§50.4)
-- (b) 100% of the Canadian set (17 refineries, 6 upgraders and Come By Chance as `RenewableDiesel`) is matched to
-  GHGRP-Canada/NPRI, AER or `NUM_SAGO` IDs.
+- (b) 100% of the Canadian set (17 refineries, 6 upgraders and Come By Chance as `RenewableDiesel`) is matched to
+  GHGRP-Canada/NPRI, AER or `NUM_SAGO` IDs, or carries a typed exception (`NoFederalReportingId{reason, checked_sources}`)
+  signed by the data steward; at most 2 exceptions, each listed in the M0 report.
```

### R1-cc_3-23 — Gates, guards and OPEN items minted in Parts VI and VII are missing from the Part X registers
- **Target:** `13_partX.md` §66.3 (`| G-M0-INTEGRITY | M0 | I |`), §66.9, §69.6. The missing IDs come from
  `10_partVII_appI.md` (§49.8 G-DATA-RIGHTS-01, §52.5 G-DATA-GUARD-01, GRD-PUB-01..06, OPEN-DATA-01..05) and
  `09_partVI.md` (§47 GRD-CONDUCT-01).
- **Category:** consistency · **Severity:** medium
- **Rationale.** I grepped the Part X range of the assembled plan and found 0 hits for G-DATA-RIGHTS-01,
  G-DATA-GUARD-01, GRD-CONDUCT-01, GRD-PUB-0x and OPEN-DATA-0x. Yet Part VII's §49.10 M0 row names G-DATA-RIGHTS-01
  and G-DATA-GUARD-01 as M0 gates, and Part X §66.3 is the M0 exit list. An implementer working from the register
  would ship M0 without the rights or guard gates. Part X §66.9 exists precisely to register gates minted elsewhere.
  Part X's G-M0-INTEGRITY row also omits three refusals that Part VII's definition requires: 509 (fitting a REF row),
  510 (lookahead) and 511 (float-corrupted ID).
- **Change:**
```diff
--- 13_partX.md (§66.3)
-| G-M0-INTEGRITY | M0 | I | Changed input → 505; missing → 506; Tier C into a pack → 508; 100% typed leaf-perturbation pass; one asupersync id in `Cargo.lock` | no M0 exit | forl-ingest, forl-src, xtask |
+| G-M0-INTEGRITY | M0 | I | Changed input → 505; missing → 506; Tier C into a pack → 508; fitting a REF row → 509; lookahead → 510; float-corrupted ID → 511; 100% typed leaf-perturbation pass; one asupersync id in `Cargo.lock` (§49.8) | no M0 exit | forl-ingest, forl-src, xtask |
+| G-DATA-RIGHTS-01 | M0 | I | §49.8 (a)–(e): registry completeness and Appendix I counts regenerate exactly; `derive` monotone; share-alike → Unpublishable; count/absence probes; zero mixed-tenant egress | no M0 exit | forl-src, xtask |
+| G-DATA-GUARD-01 | M0 | I | §52.5: seeded ≥ 50-artifact corpus, every violation refused, no false refusal of relay or compliant computed artifacts | no public artifact ships (513) | forl-src, forl-public |
--- 13_partX.md (§66.9, append)
+| GRD-PUB-01..06 | §52.5 | M0 | I | publication-guard rules; enforced by G-DATA-GUARD-01 | 513 | forl-src |
+| GRD-CONDUCT-01 | §47 | M2 (first real tenant) | K | one policy or model digest per regional market of real competitors | tenant refused | forl-market [U: owner as proposed] |
--- 13_partX.md (§69.6, append)
+| OPEN-DATA-01..05 (§49, §52.5) | Fenceline open items; OPEN-DATA-03 routed separately (R1-cc_3-04), OPEN-DATA-05 guard parameters | as stated in Part VII (e.g. threshold 3, F4s internal) | counsel review (OPEN-DATA-05); operator store choice (OPEN-DATA-03) |
```

### R1-cc_3-24 — INV-FLG-01 ("`fs_qty` only in `forl-qty`") conflicts with the fs-thermochem API the bridge must call
- **Target:** `11_partVIII.md` §56.1, `**Invariants, gates, kills.** INV-FLG-01: one importer per upstream (`fs_matdb` +
  `fs_blake3` → `forl-matdb`;`; §55.3 layering (`forl-thermo-bridge` (K, M1, no default features) is the sole
  `fs_thermochem` importer`).
- **Category:** architecture · **Severity:** medium
- **Rationale.** I checked FrankenSim at commit `819d36bd` (read-only). `PengRobinsonMixtureV1::two_phase_flash_pt` takes
  `temperature: Temperature, pressure: Pressure`, imported as `use fs_qty::{Density, MolarMass, Pressure, Temperature};`
  (`crates/fs-thermochem/src/eos/peng_robinson.rs:13`), and `PengRobinsonComponentV1` has `fs_qty` fields.
  `fs-thermochem`'s `lib.rs` re-exports `fs_qty::chemistry::{…}` and `fs_qty::semantic::{Composition, …}` but not
  `Temperature` or `Pressure`. So `forl-thermo-bridge` cannot call the flash without naming `fs_qty` types. Either it
  takes a direct `fs-qty` dependency, which breaks INV-FLG-01, or `forl-qty` exposes a boundary module, which neither
  part specifies. This is the Flange case of FE-30's "transitive reach". The fix makes the route explicit and
  testable.
- **Change:**
```diff
--- 11_partVIII.md (§56.1)
-**Invariants, gates, kills.** INV-FLG-01: one importer per upstream (`fs_matdb` + `fs_blake3` → `forl-matdb`;
-`fs_thermochem` → bridge; `fs_qty` → `forl-qty`; INV-OWN-01). INV-FLG-02: no FS type in a durable schema
+**Invariants, gates, kills.** INV-FLG-01: one importer per upstream (`fs_matdb` + `fs_blake3` → `forl-matdb`;
+`fs_thermochem` → bridge; `fs_qty` → `forl-qty`; INV-OWN-01). Because the FS flash API takes `fs_qty::Temperature`
+and `fs_qty::Pressure` (`fs-thermochem/src/eos/peng_robinson.rs:13` @`819d36bd`), `forl-qty` exports a
+`fs_boundary` module (conversions to and from those types), and the bridge reaches `fs_qty` only through it. An
+xtask lint fails if `fs-qty` appears in any `Cargo.toml` other than `forl-qty`'s, or if a `fs_qty::` path appears
+outside `forl-qty`. INV-FLG-02: no FS type in a durable schema
```

### R1-cc_3-25 — Appendix I and the §48 tables are hand-maintained copies, and the generator lives in wiped scratch
- **Target:** `10_partVII_appI.md` §49.8 G-DATA-RIGHTS-01 (a), `- (a) Every `SRC:` row in `registries/sources.toml` has a
  tier, a right, obligations and a classifier version, and the`; Appendix I (DRAFTER NOTES: "the D10-v2 cells were
  edited in place and counted by hand").
- **Category:** dedupe / correctness · **Severity:** medium
- **Rationale.** My recount found the counts correct today. Three things still make drift likely. (1) The §48 tables
  repeat Appendix I's Grain, Cadence, From and Status columns by hand. (2) Appendix I's D10-v2 rights cells were
  edited by hand because the generator still encodes D10-v1, and that warning is only in DRAFTER NOTES, which the
  assembler strips, so the assembled plan no longer says it. (3) The generator exists only in a machine-specific
  `$BUILD_SSD` scratch path quoted in the part file's DRAFTER NOTES. Scratch is wiped, and AGENTS.md forbids
  hardcoding that volume in committed content. G-DATA-RIGHTS-01 (a) says the counts "regenerate exactly from the
  registry", but no in-tree generator exists to do it. Single home: `registries/sources.toml`. Appendix I and the
  §48 per-family columns are generated, and CI diffs them.
- **Change:**
```diff
--- 10_partVII_appI.md (§49.8)
-- (a) Every `SRC:` row in `registries/sources.toml` has a tier, a right, obligations and a classifier version, and the
-  Appendix I counts regenerate exactly from the registry.
+- (a) Every `SRC:` row in `registries/sources.toml` has a tier, a right, obligations and a classifier version, and
+  `xtask gen-appendix-i` (in-tree from M0, encoding the D10-v2 classifier of §49.3; the drafting-time scratch
+  generator encodes D10-v1 and is not reused) regenerates Appendix I's rows and counts and the §48 Grain / Cadence /
+  From / Status columns byte-identically from the registry. Until it lands, Appendix I's D10-v2 rights cells are
+  hand-edited (recounted in R1: totals match).
```

### R1-cc_3-26 — A sandbox-fork cost line cites G-SP-03a for a claim that now belongs to G-SP-03b
- **Target:** `09_partVI.md` §41.10, `- **Cost.** Budgets are sized against G-SP-03a's held claim (64 forks in ≤ 5 s on 8
  cores, FE-03) with the interim`.
- **Category:** consistency · **Severity:** medium
- **Rationale.** Part X §66 split the gate: G-SP-03a is the rate (≥ 300 hourly refinery-years per core-hour, interim
  budget 100), and G-SP-03b is the fork latency ("64 × 30-day what-if forks in ≤ 5 s on 8 cores, **on the Day clock
  with event zoom**"). Part VI attaches the fork clause to 03a and drops the Day-clock condition. That condition
  matters: an agent sizing hourly forks against "64 in 5 s" would over-commit, because Part X only claims hourly forks
  once a measured rate allows it. Sandbox budgets should cite both arms with their conditions.
- **Change:**
```diff
--- 09_partVI.md (§41.10)
-- **Cost.** Budgets are sized against G-SP-03a's held claim (64 forks in ≤ 5 s on 8 cores, FE-03) with the interim
-  planning budget of 100 refinery-years per core-hour. `sandbox_new --world <seeded>` opens a private gym fork with
+- **Cost.** Budgets are sized against G-SP-03b's held claim (64 × 30-day forks in ≤ 5 s on 8 cores, on the Day clock
+  with event zoom; hourly forks only as G-SP-03b allows) and G-SP-03a's interim planning budget of 100 refinery-years
+  per core-hour (FE-03). `sandbox_new --world <seeded>` opens a private gym fork with
```

### R1-cc_3-27 — Part VIII cites GATE-SP-08, which is not a registered alias, and two terms are undefined
- **Target:** `11_partVIII.md` §55.2, `1/2/4/8 workers (GATE-SP-08), and the weakest dependency's class.`; §56 W-4 row
  `M5–M6 after RECONV (INT-9)`.
- **Category:** consistency / clarity · **Severity:** medium
- **Rationale.** Part X §66.7 aliases "all `GATE-M*`, `GATE-DATA-*`" to `G-`, and nothing else. `GATE-SP-08` resolves
  to nothing. The canonical gate is G-SP-08 ("identical C1 trajectories on one ISA at 1/2/4/8 workers"). "RECONV
  (INT-9)" appears in the assembled plan only in Part VIII, the crate table and Part XI, and is never defined. It
  gates W-4, `l3-physics` and `forl-fsim-worker`'s M6 scope, so an agent cannot tell when W-4 may start. I could not
  find a source for it, **[U]**.
- **Change:**
```diff
--- 11_partVIII.md (§55.2)
-  1/2/4/8 workers (GATE-SP-08), and the weakest dependency's class. One-host perturbation never establishes cross-host
+  1/2/4/8 workers (G-SP-08), and the weakest dependency's class. One-host perturbation never establishes cross-host
--- 11_partVIII.md (§56)
-| W-4 heavy physics | L3 truth generators (`l3-physics`): domain-general FS Components; species packs for FS consumers | M5–M6 after RECONV (INT-9); `l3-physics` at M6 | whole case |
+| W-4 heavy physics | L3 truth generators (`l3-physics`): domain-general FS Components; species packs for FS consumers | M5–M6 after RECONV (INT-9: the upstream FrankenSim reconvergence milestone — **[U]**: define it here with its source and its checkable exit condition, or replace it with a named UA-FORL ask); `l3-physics` at M6 | whole case |
```

---

## Low

### R1-cc_3-28 — §42.5 still says the identifiability code is unassigned and points at §11
- **Target:** `09_partVI.md` §42.5, `code (FE-06; the number is assigned in the refusal catalogue, §11, because 113 is
  contested), rather than an`.
- **Category:** consistency · **Severity:** low
- **Rationale.** The lead settled this as `FORL-REF-205 reconciliation_unidentifiable` (§60.9; LEAD_INTEGRATION_LOG
  "identifiability → 205"). §11 is not the refusal catalogue; §60.9 is.
- **Change:**
```diff
--- 09_partVI.md (§42.5)
-together in every admissible re-solve), the verb returns the reconciliation-identifiability refusal, which has its own
-code (FE-06; the number is assigned in the refusal catalogue, §11, because 113 is contested), rather than an
-arbitrary split.
+together in every admissible re-solve), the verb returns `FORL-REF-205 reconciliation_unidentifiable` (FE-06; §60.9),
+rather than an arbitrary split.
```

### R1-cc_3-29 — The FORL-REF-311 example breaks INV-SG-3 with a free-text `human_act`
- **Target:** `09_partVI.md` §41.8, `"fix":{"human_act":"budget owner raises or reallocates the approver budget","role":
  "OpsManager@SITE-000412"},`.
- **Category:** consistency · **Severity:** low
- **Rationale.** INV-SG-3 says: "Every `fix` parses and names a registered verb or a named human act", and it is a
  generated test over the catalogue. The worked example in the same section would fail that test, because it is
  free text and no `HA-` id exists for setting the approver budget (§44.7 lists none). The fix mints one.
- **Change:**
```diff
--- 09_partVI.md (§41.8)
- "fix":{"human_act":"budget owner raises or reallocates the approver budget","role":"OpsManager@SITE-000412"},
+ "fix":{"human_act":"HA-APPROVER-BUDGET","role":"OpsManager@SITE-000412"},
--- 09_partVI.md (§44.7, human-acts table; add after HA-RATIFY)
+| HA-APPROVER-BUDGET (new) | raise or reallocate an approver-class's A2 review budget (GB-B4-2) | DoA (§45.4) | all | budget owner (site_policy) | every A2 class; FORL-REF-311 |
```

### R1-cc_3-30 — `what_binds` is both an `ask` kind and an `explain` verb
- **Target:** `09_partVI.md` §41.5, `` | `ask` | typed questions (flagged) | `ask` — kinds `value_crude`, `explain_gap`,
  `can_we_meet`, `what_binds`, ``.
- **Category:** dedupe / consistency · **Severity:** low
- **Rationale.** FE-22 made `what_binds` "a non-`ask` verb reachable while `ask` is flagged off", and §41.5's `explain`
  cluster lists it. Listing it again as an `ask` kind gives two schemas for one question, so G-SG-05's diff-identical
  surfaces check covers two shapes, and G-SG-03's verbs-only vs question-first A/B counts the same capability on both
  sides. The fix keeps it only as the verb, and lets `ask` route to it.
- **Change:**
```diff
--- 09_partVI.md (§41.5)
-| `ask` | typed questions (flagged) | `ask` — kinds `value_crude`, `explain_gap`, `can_we_meet`, `what_binds`, `which_tank`, `next_best_info`, `is_this_a_change` |
+| `ask` | typed questions (flagged) | `ask` — kinds `value_crude`, `explain_gap`, `can_we_meet`, `which_tank`, `next_best_info`, `is_this_a_change` (a binding-constraint question routes to the `explain` verb `what_binds`, FE-22) |
```

### R1-cc_3-31 — Phase labels "pilot" and "M2 (conditional)" do not match the spine, and the OT/cyber review start sits in the M4 row
- **Target:** `09_partVI.md` §45.9 rows G-WAR-04 (`| pilot |`) and G-WAR-05 (`| M2 (conditional) |`); §46.5 M3/M4 rows.
- **Category:** consistency / clarity · **Severity:** low
- **Rationale.** Spine ADR-018 names the phase M2-Pilot (with M2′-Public in parallel). Part X files G-WAR-04/05 under
  §66.5 "M2-PILOT". The §46.5 M4 row says the review "must start by M3", but nothing in the M3 row starts it, so a
  reader planning M3 would miss it.
- **Change:**
```diff
--- 09_partVI.md (§45.9)
-| G-WAR-04 | Approver OC curve: ≥ 200 salts per approver-class at budgeted volume with the declared miss bound (FE-15 replaces B4's 29/0) | pilot |
-| G-WAR-05 | First grant: all six steps for one FORL-ledger class (DC-FCST, or DC-DQ flags) (BET-14a); under OPEN-OWN-01 (a) it is evaluated in shadow and no grant is signed | M2 (conditional) |
+| G-WAR-04 | Approver OC curve: ≥ 200 salts per approver-class at budgeted volume with the declared miss bound (FE-15 replaces B4's 29/0) | M2-Pilot |
+| G-WAR-05 | First grant: all six steps for one FORL-ledger class (DC-FCST, or DC-DQ flags) (BET-14a); under OPEN-OWN-01 (a) it is evaluated in shadow and no grant is signed | M2-Pilot (conditional) |
--- 09_partVI.md (§46.5)
-| M3 | TUI; G-WAR-06 | FORL-ledger grants renew under carry-over rules | — |
-| M4 | integrity and capital views | — | OT/cyber review of the pilot write lane runs (it must start by M3 to finish by M5 at the 6–18 month size) |
+| M3 | TUI; G-WAR-06 | FORL-ledger grants renew under carry-over rules | OT/cyber review of the pilot write lane **starts** (option (c) only; 6–18 months to finish by M5) |
+| M4 | integrity and capital views | — | OT/cyber review of the pilot write lane continues |
```

### R1-cc_3-32 — Two wrong section cross-references in §48
- **Target:** `10_partVII_appI.md` §48.2, `not M0-core: M0-core is the ~10 families that close the crosswalk and feed M1
  (DR-X1-6; §49.6).`; §48.18, `§49.8 gives phases per crate.`
- **Category:** consistency · **Severity:** low
- **Rationale.** §49.6 is "Vintages and the lookahead rule", and M0-core is defined in §49.8 ("M0-core, M0-extended and
  the M0 data gates"). Phases per crate are in §49.10 ("Phases"), not §49.8.
- **Change:**
```diff
--- 10_partVII_appI.md (§48.2)
-  not M0-core: M0-core is the ~10 families that close the crosswalk and feed M1 (DR-X1-6; §49.6).
+  not M0-core: M0-core is the ~10 families that close the crosswalk and feed M1 (DR-X1-6; §49.8).
--- 10_partVII_appI.md (§48.18)
-§49.8 gives phases per crate. The public record is calendar-bound: archive, forecast and blind-vintage work are exempt
+§49.10 gives phases per crate. The public record is calendar-bound: archive, forecast and blind-vintage work are exempt
```

### R1-cc_3-33 — The Part VIII heading lacks the em dash required by spine §10
- **Target:** `11_partVIII.md` line 1, `# PART VIII MATERIALS DATA AND FRANKENSIM (Flange)`.
- **Category:** consistency · **Severity:** low
- **Rationale.** Spine §10 fixes the format as `# PART <roman> — <TITLE>`, and Parts II, IV, VI, VII, IX, X and XI
  follow it. The missing dash copies spine §4's table cell. Part V (`08_partV.md`) has the same defect but is outside
  my scope. Tools that split the assembled plan on `# PART .* — ` would miss this Part.
- **Change:**
```diff
--- 11_partVIII.md (line 1)
-# PART VIII MATERIALS DATA AND FRANKENSIM (Flange)
+# PART VIII — MATERIALS DATA AND FRANKENSIM (Flange)
```

### R1-cc_3-34 — One-shock counting of HC-12 with HC-22 has no stated rule
- **Target:** `10_partVII_appI.md` §52.3 G-M1-HINDCAST-W1, `- At least 4 of the 5 scored shocks fall within their
  pre-registered bands.`
- **Category:** clarity · **Severity:** low
- **Rationale.** Appendix I note 11 and the HC-22 row (`**1** (with HC-12)`) count HC-12 and HC-22 as one shock, and
  that is what makes Wave 1 "5 scored shocks" and M2′ "18". No rule says when two events merge, and the merge changes
  the denominator of both the 4/5 pass line and KILL-M1-ARCH (≥ 2 of 5 misses). Without a rule, a future merge could
  be used to drop a missed shock from the count.
- **Change:**
```diff
--- 10_partVII_appI.md (§52.3)
-- At least 4 of the 5 scored shocks fall within their pre-registered bands. B5's trough ±5 pp and half-life ±40% are
-  the starting bands, applied to scored outputs only, and they are a **TARGET** re-registered before the run.
+- At least 4 of the 5 scored shocks fall within their pre-registered bands. B5's trough ±5 pp and half-life ±40% are
+  the starting bands, applied to scored outputs only, and they are a **TARGET** re-registered before the run.
+  Merge rule: two events count as one scored shock only when their scored windows overlap and they share scored
+  outputs (HC-12 with HC-22: the WCS differential and CBR over the TMX/Line 3 capacity path); the merge is fixed in
+  the `HindcastDecl` before the run and scored on the joint window.
```

### R1-cc_3-35 — BET-WAR-3 should be zero-padded as BET-WAR-03
- **Target:** `09_partVI.md` §45.5, `- **Version carry-over (G-WAR-06; HYPOTHESIS, BET-WAR-3).**`, and §45.9 G-WAR-06 row
  `(BET-WAR-3)`.
- **Category:** consistency · **Severity:** low
- **Rationale.** Part X §66 registers it as `BET-WAR-03` ("validated (BET-WAR-03)"). Part 0's ID grammar zero-pads
  numbered IDs (`OPEN-OWN-01..19 … zero-padded`). A grep for `BET-WAR-03` misses Part VI's two uses.
- **Change:**
```diff
--- 09_partVI.md (§45.5)
-- **Version carry-over (G-WAR-06; HYPOTHESIS, BET-WAR-3).** A new principal version starts one level below its
+- **Version carry-over (G-WAR-06; HYPOTHESIS, BET-WAR-03).** A new principal version starts one level below its
--- 09_partVI.md (§45.9)
-| G-WAR-06 | Version carry-over validated (BET-WAR-3); fallback: full re-earn per version, E limited to sub-weekly classes | M3 |
+| G-WAR-06 | Version carry-over validated (BET-WAR-03); fallback: full re-earn per version, E limited to sub-weekly classes | M3 |
```

---

**Not proposed (checked).** I found no reason to reopen any spine decision. ADR-020's lanes, ADR-022 consume-never-fork
and FE-23's two licence classes are applied consistently in all three parts, apart from the rows fixed above. Part VIII's
upstream asks (UA-FORL-xx) are routed through the owner as ADR-022 requires.
