# Plan Review — Round 3 (`agy_1`)

- **Reviewer:** `agy_1`
- **Scope:** Whole assembled plan (`COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`, 19,535 lines across `planning/plan_parts/01_part0_partI.md`–`15_appendices.md`), audited against Round-2 dispositions (`R2_*_DISPOSITION.md`, `R2_SWEEP_01_11.md`), `PLAN_SPINE.md`, and the Round-3 review brief.
- **Verdict on the three Round-3 focus areas:**
  1. **Round-2 contradictions:** Round 2 introduced or left unsynced several hard architectural contradictions — most critically an upward layering violation (`forl-gym` E → `forl-surface` U, `R3-agy_1-01`), an M0 crate-closure / `INV-OWN-01` violation in `GRD-PUB-03` (`R3-agy_1-02`), an unbuildable M0 `forl warrant release` path (`R3-agy_1-03`), a `forl-warrant` (K) → `forl-market` (E) layering violation in `GRD-CONDUCT-01` (`R3-agy_1-04`), a dropped `fs-voi` runtime pin & M2 VOI gate (`R3-agy_1-07`), ghost/desynced gates (`G-INTEG-06`, `G-WAR-07`, `R3-agy_1-08`), a direct single-bead self-contradiction in `BD-017` (`R3-agy_1-09`), an unsynced `BET-05` falsifier + wrong `§23` reference (`R3-agy_1-10`), a three-way `UnitKind` count (22 vs 23 vs 25, `R3-agy_1-11`), a `CrudeValuationCard` LN-1/LN-2 lane-promotion violation (`R3-agy_1-12`), and divergent duplicate Rust definitions (`R3-agy_1-16`, `R3-agy_1-17`).
  2. **Dedupe:** Substantial duplication remains with active drift in Appendix G vs `§56.1`/`§59.3` (`R3-agy_1-19`), `§64.8` vs `§61.5`/`§63.4` (`R3-agy_1-20`), `§61.4`/`§63.6` vs `§26.6`/`§40.2` (`R3-agy_1-21`), and `§69.3`/`§31.10` vs `§46.4`/`§62.6` (`R3-agy_1-22`), plus duplicated Rust types consolidated in `R3-agy_1-12`, `R3-agy_1-16`, `R3-agy_1-17`, and `R3-agy_1-24`.
  3. **Can Part XI be executed as written?** **Not cleanly without fixes.** `check_beads.py` (338 beads, 957 edges, 0 cycles) and `check_gates.py` both exit 0 today, but mask four real execution defects: `BD-001` demands a compiled registry lint before `BD-021`/`BD-032` exist (`R3-agy_1-05`), `BD-096` consumes `BD-039` instead of `BD-281` in violation of `BD-281`'s explicit rule (`R3-agy_1-05`), `BD-249` has an OR-trigger / AND-`NotTriggered` mismatch with its `br` dependency list (`R3-agy_1-05`), and five M3–M6 beads — including critical-path M4/M6 exit blockers `BD-315` and `BD-279` — hard-depend on `WP-M2-04` (`M2-PUBLIC`) beads that `BD-242` declares "observed, never blocks" (`R3-agy_1-06`). In addition, `gen_partXI/gen.py` ignores all 127 `gate=` annotations in `beads_{a,b,c}.txt` while `tmpl.md` hardcodes `§70.17` by hand, and `check_gates.py` has five parsing blind spots (`R3-agy_1-08`).
- **Summary of proposals (30 total):** 6 `critical` (`R3-agy_1-01`–`06`), 12 `high` (`R3-agy_1-07`–`18`), 10 `medium` (`R3-agy_1-19`–`28`), 2 `low` (`R3-agy_1-29`–`30`). Every `-` line below quotes `planning/plan_parts/*.md` verbatim; for `14_partXI.md` edits, the corresponding `planning/plan_parts/gen_partXI/` source file is also named so regenerated output stays authoritative.

---

## Critical Proposals

### R3-agy_1-01 — Fix R2-agy_1-11 upward layering violation (`forl-gym` E → `forl-surface` U)

- **Target:** `planning/plan_parts/09_partVI.md` (`§41.6`, anchor `"ActorPortBackend: SurfaceBackend"`); `planning/plan_parts/12_partIX.md` (`§60.3`, anchor `| forl-surface | U |`); `planning/plan_parts/14_partXI.md` (`§72.7`, `BD-196`, anchor `| BD-196 | 0 |`, generator source `planning/plan_parts/gen_partXI/beads_b.txt` L462).
- **Category:** `architecture`
- **Severity:** `critical`
- **Rationale:** Round 2 (`R2-agy_1-11`) defined `SurfaceBackend` in `forl-surface` (Layer **U**) and implemented `ActorPortBackend: SurfaceBackend` inside `forl-gym` (Layer **E**). Under `§60.2` (`12_partIX.md:581`), Layer E may depend only on `S0, S1, K, E` — never Layer U — so `xtask lint deps` (`L-1`, `BD-023`) rejects `forl-gym → forl-surface` at build time. The fix preserves `INV-OWN-03` compile-fail isolation with zero new crate edges: `forl-surface` (U) **already** depends on `forl-gym-contract` (K, `12_partIX.md:658`), which is the canonical home of `ActorPort` (`12_partIX.md:628`). Placing `ActorPortBackend<'a>(&'a mut dyn ActorPort)` inside `forl-surface` (Layer U → Layer K) keeps dependencies strictly downward, keeps `forl-world`/`forl-truth`/`forl-gym` out of `forl-surface`'s closure, and lets us delete the stale `(cross-part follow-up)` note at `09_partVI.md:257`.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §41.6 Projections and the envelope
-| Seats | `forl-gym` `ActorPort` (R1 ADR-010), adapted as `ActorPortBackend: SurfaceBackend` inside `forl-gym` | the seat's verb set and observation schema in `AuthorityUniverse::Gym` | `EvaluationOnly` reads (703); any conversion to a real proof (INV-WAR-3) | M1 |
+| Seats | `forl-gym-contract` `ActorPort` (R1 ADR-010), adapted as `ActorPortBackend: SurfaceBackend` inside `forl-surface` over `forl-gym-contract::ActorPort` (Layer U → K, L-1 compliant) | the seat's verb set and observation schema in `AuthorityUniverse::Gym` | `EvaluationOnly` reads (703); any conversion to a real proof (INV-WAR-3) | M1 |
 
-**One dispatch seam (R2-agy_1-11; DESIGN).** `forl-surface` defines a narrow `SurfaceBackend` trait (verb call in,
-envelope out) and depends on `forl-wire`, not on the K, E and V crates behind the verbs. `WireBackend` serves the
-CLI, TUI and MCP; `ActorPortBackend` (in `forl-gym`) serves in-process seats, so `forl-surface` never links
-`forl-world` or `forl-truth` (INV-OWN-03 compile-fail isolation holds) and stays inside its 6–10 kLOC budget. All
-four projections then share one dispatch path, which is what G-SG-05 parity measures. The crate-map rows in Part IX
-§60.3 gain the `wire` dependency (cross-part follow-up).
+**One dispatch seam (R2-agy_1-11; DESIGN).** `forl-surface` defines a narrow `SurfaceBackend` trait (verb call in,
+envelope out) and depends on `forl-wire` and `forl-gym-contract` (K), not on `forl-gym`, `forl-world`, `forl-truth`
+or the other E/V crates behind the verbs. `WireBackend` serves the CLI, TUI and MCP; `ActorPortBackend` (in
+`forl-surface`, wrapping `&mut dyn forl_gym_contract::ActorPort`) serves in-process seats without a forbidden E → U
+edge (`§60.2` L-1), so `forl-surface` never links `forl-world` or `forl-truth` (INV-OWN-03 compile-fail isolation
+holds) and stays inside its 6–10 kLOC budget. All four projections share one dispatch path, which is what G-SG-05
+parity measures (`§60.3` carries `wire` on `forl-surface`).
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.3 The crate table
-| forl-surface | U | Sightglass | verb and question registry, envelopes, flags; `SurfaceBackend` (`WireBackend`; `ActorPortBackend` lives in `forl-gym`) | warrant, gym-contract, claim, registry, wire | — | M1 | 6–10 |
+| forl-surface | U | Sightglass | verb and question registry, envelopes, flags; `SurfaceBackend` (`WireBackend` and `ActorPortBackend` over `gym-contract::ActorPort`, preserving L-1 and INV-OWN-03) | warrant, gym-contract, claim, registry, wire | — | M1 | 6–10 |
```

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §72.7 WP-M1-12 (also update planning/plan_parts/gen_partXI/beads_b.txt L462 `surface`)
-| BD-196 | 0 | `forl-surface`: verb and question registry, envelopes, flags (FE-22) | BD-080, BD-140, BD-046, BD-032, BD-045 | ≤ 7 tools per cluster; `what_binds` is a non-`ask` verb reachable with `ask` flagged off; `warrant_show` appears once. Test `SurfaceBackend`, `WireBackend` and the gym-owned `ActorPortBackend` through the same envelopes. | e2e |
+| BD-196 | 0 | `forl-surface`: verb and question registry, envelopes, flags (FE-22) | BD-080, BD-140, BD-046, BD-032, BD-045 | ≤ 7 tools per cluster; `what_binds` is a non-`ask` verb reachable with `ask` flagged off; `warrant_show` appears once. Test `SurfaceBackend`, `WireBackend` and `forl-surface`'s `ActorPortBackend` (over `forl-gym-contract::ActorPort`, L-1 clean) through the same envelopes. | e2e |
```

---

### R3-agy_1-02 — Fix M0 crate-closure and `INV-OWN-01` violation in `GRD-PUB-03` LP disclosure audit

- **Target:** `planning/plan_parts/10_partVII_appI.md` (`§52.5`, anchor `| GRD-PUB-03 |`).
- **Category:** `architecture`
- **Severity:** `critical`
- **Rationale:** Round 2 (`R2-agy_1-17`) added a linear interval-disclosure check to `GRD-PUB-03` specifying `"two LPs per subset on the admitted cold backend, fsci-opt or fmine-lp, OPEN-OWN-17"`. `GRD-PUB-03` lives in `forl-public` (Layer V, **M0**) and is gated by `G-DATA-GUARD-01` (`BD-297`, **M0**). This violates three workspace invariants at once: (1) `forl-public` (`12_partIX.md:651`) has no Cargo dependency on `forl-opt`, `fsci-opt`, or `fmine-lp`; (2) `forl-opt` does not exist until **M1** (`12_partIX.md:631, 684`; `BD-128`), and `BD-297` has no dependency on Spike B (`BD-096`) or `BD-128`; (3) importing `fsci-opt` or `fmine-lp` directly in `forl-public` violates `INV-OWN-01` (`FD-07`/`FD-16` confine LP backends behind `forl-opt`). At M0, the 0/1 aggregate-by-site incidence tables are tiny (PADD / sub-PADD / state cells over ≤ 130 US + CA sites), so `forl-public` should run the exact-rational row-space rank check plus a small self-contained exact-rational / bounded simplex interval checker at M0, optionally delegating large-table interval checks to `forl-opt` behind an M1 feature if needed.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ §52.5 The public-lane publication guard
-| GRD-PUB-03 | FORL-computed aggregates are published only for cells with at least 3 sites, **and** no published cell, together with any other FORL-published or relayed aggregate over the same period and series, may let a cell of fewer than 3 sites be derived by differencing (complementary suppression, checked over the whole release plus prior releases of the same series). **Audit (R2-agy_1-17).** Pairwise checks miss sums such as US − (PADD 1 + 2 + 3 + 4) = PADD 5, so the check is linear: build the 0/1 aggregate-by-site incidence matrix *A* over the candidate release, prior releases of the series and relayed aggregates for the same period. A site subset *S* with 1 ≤ \|*S*\| < 3 is exactly disclosed when its indicator `e_S` lies in the row space of *A* (an exact rational rank test; *A* is 0/1). It is interval-disclosed when the range of `e_S·x` over `A x = b`, `0 ≤ x ≤ cap` is narrower than the declared protection interval (two LPs per subset on the admitted cold backend, `fsci-opt` or `fmine-lp`, OPEN-OWN-17). Either refuses the candidate cell with 513. The protection interval is a DESIGN default under OPEN-DATA-05. Relayed agency aggregates pass unchanged. This mirrors StatCan's suppression of one- and two-refiner provinces (E108; StatCan's exact secondary-suppression method is **[U]**); thresholds are DESIGN defaults (OPEN-DATA-05) |
+| GRD-PUB-03 | FORL-computed aggregates are published only for cells with at least 3 sites, **and** no published cell, together with any other FORL-published or relayed aggregate over the same period and series, may let a cell of fewer than 3 sites be derived by differencing (complementary suppression, checked over the whole release plus prior releases of the same series). **Audit (R2-agy_1-17).** Pairwise checks miss sums such as US − (PADD 1 + 2 + 3 + 4) = PADD 5, so the check is linear: build the 0/1 aggregate-by-site incidence matrix *A* over the candidate release, prior releases of the series and relayed aggregates for the same period. A site subset *S* with 1 ≤ \|*S*\| < 3 is exactly disclosed when its indicator `e_S` lies in the row space of *A* (an exact rational rank test; *A* is 0/1). It is interval-disclosed when the range of `e_S·x` over `A x = b`, `0 ≤ x ≤ cap` is narrower than the declared protection interval (two small LPs per subset, solved at M0 by a self-contained exact-rational simplex helper in `forl-public` so M0 stays free of `forl-opt`/M1 solver deps and preserves `INV-OWN-01`; from M1, large multi-table releases may optionally route through `forl-opt` behind an M1 feature under OPEN-OWN-17). Either refuses the candidate cell with 513. The protection interval is a DESIGN default under OPEN-DATA-05. Relayed agency aggregates pass unchanged. This mirrors StatCan's suppression of one- and two-refiner provinces (E108; StatCan's exact secondary-suppression method is **[U]**); thresholds are DESIGN defaults (OPEN-DATA-05) |
```

---

### R3-agy_1-03 — Make `forl warrant release` (`INV-WAR-14`) buildable and testable at M0

- **Target:** `planning/plan_parts/09_partVI.md` (Phase table line 34, `§43.8` line 826, `§44.9` lines 1108–1110); `planning/plan_parts/12_partIX.md` (`§59.3` `FD-21` line 526, `§60.3` `forl-cli` line 660); `planning/plan_parts/14_partXI.md` (`§72.7`, `BD-101` line 1093, generator source `planning/plan_parts/gen_partXI/beads_a.txt` L485).
- **Category:** `architecture`
- **Severity:** `critical`
- **Rationale:** `INV-WAR-14` (`09_partVI.md:826`) mandates an **M0 test on the CLI path** (`forl warrant release`: double release → 303; crash between spend and dispatch record → neither persists), and `§44.9` (`09_partVI.md:1108–1110`) specifies that `forl warrant release` links `forl-warrant` (K), holds public keys only, and verifies the token's signature chain in process. None of the M0 crate, upstream-pin, surface-schedule, or bead specs support this:
  1. `12_partIX.md:660` gives `forl-cli` M0 deps `registry, store, types, wire; surface (M1)` — omitting `warrant` and any signature verifier.
  2. `12_partIX.md:526` (`FD-21`) lists signature-crate consumers `forl-signer`, `forl-verify`, `forl-warrantd` — omitting `forl-cli` (or a public-key verification helper in `forl-warrant`).
  3. `09_partVI.md:34` omits `warrant release` from M0 Sightglass.
  4. `BD-101` (`14_partXI.md:1093`, `forl-cli` M0) does not depend on `BD-080` (`forl-warrant`), `BD-081` (double-spend/digest-swap), or `BD-083` (`forl-signer` dev keys), and does not test `warrant release`.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ Part VI phase table
-| M0 | registry-generated CLI (`verbs.toml` rows with `phase = "M0"`, so INV-SG-1 holds from M0; R2-agy_1-28): `ingest_run` and `assure_public` (Admin, CLI only), `state_query --domain atlas` (the public site table and series), `forecast_register` (M0-FORECAST registrations), `doctor`, `robot_docs`, `schema`; refusal catalogue generated from `refusals.toml`; one envelope emitter | registries load; INV-WAR-1/3/5/7 tests; `decision_classes.toml` and `human_acts.toml` v0 checked by INV-WAR-12 at load; signer key-custody proof | G-WAR-01, G-WAR-02 |
+| M0 | registry-generated CLI (`verbs.toml` rows with `phase = "M0"`, so INV-SG-1 holds from M0; R2-agy_1-28): `ingest_run` and `assure_public` (Admin, CLI only), `warrant release` (Dispatch, CLI only, in-process public-key check for INV-WAR-14), `state_query --domain atlas` (the public site table and series), `forecast_register` (M0-FORECAST registrations), `doctor`, `robot_docs`, `schema`; refusal catalogue generated from `refusals.toml`; one envelope emitter | registries load; INV-WAR-1/3/5/7/14 tests; `decision_classes.toml` and `human_acts.toml` v0 checked by INV-WAR-12 at load; signer key-custody proof | G-WAR-01, G-WAR-02 |
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §59.3 Foundation dependency ledger
-| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate; suite precedent `ed25519-dalek =3.0.0` in frankensearch) | `forl-signer`, `forl-verify`, `forl-warrantd` | pin; non-suite: provisional for non-durable M0–M1 keys; durable signing waits on OPEN-OWN-19 (§69.2) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
+| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate; suite precedent `ed25519-dalek =3.0.0` in frankensearch) | `forl-signer`, `forl-verify`, `forl-warrantd`, `forl-warrant` (public-key verification only, consumed by `forl-cli` `warrant release` under INV-WAR-14) | pin; non-suite: provisional for non-durable M0–M1 keys; durable signing waits on OPEN-OWN-19 (§69.2) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
@@ §60.3 The crate table
-| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes | registry, store, types, wire; surface (M1) | — | M0 | 4–8 |
+| forl-cli | U | Sightglass | robot-mode CLI, §60.9 exit codes, `warrant release` in-process A2 verifier (INV-WAR-14, public keys only, zero edge to `forl-signer`) | registry, store, types, wire, warrant; surface (M1) | — | M0 | 4–8 |
```

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §72.7 WP-M0-10 (also update planning/plan_parts/gen_partXI/beads_a.txt L485 `cli`)
-| BD-101 | 0 | `forl-cli` M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public`, `forl ingest run` (Admin verbs with M0 phase and cli_path, INV-SG-1) | BD-032, BD-034, BD-031, BD-018, BD-027, BD-045, BD-062 | Every refusal prints code, key, typed fix and exit; JSON envelopes stable; doctor warns at 80% LOC and refuses a planned card rate above the applicable role budget (at-budget and over-budget plans both tested). CLI exercises Admin CLI paths from M0 and `doctor --rulings` resolves live defaults and blockers. | e2e refusal |
+| BD-101 | 0 | `forl-cli` M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public`, `forl ingest run`, `forl warrant release` (M0 CLI verbs with `cli_path`, INV-SG-1, INV-WAR-14) | BD-032, BD-034, BD-031, BD-018, BD-027, BD-045, BD-062, BD-080, BD-081, BD-083 | Every refusal prints code, key, typed fix and exit; JSON envelopes stable; doctor warns at 80% LOC and refuses a planned card rate above the applicable role budget (at-budget and over-budget plans both tested). CLI exercises Admin CLI paths from M0, `doctor --rulings` resolves live defaults and blockers, and `forl warrant release` proves INV-WAR-14 using dev public keys only (double release → 303; crash between token spend and `EffectDispatch{adapter: "null"}` leaves neither persisted; `cargo tree -i forl-signer` empty). | e2e refusal authority |
```

---

### R3-agy_1-04 — Fix `GRD-CONDUCT-01` layering violation (`forl-warrant` K → `forl-market` E) and wire `registries/tenants.toml`

- **Target:** `planning/plan_parts/09_partVI.md` (`§47.5` lines 1517–1518, `§47.9` line 1559); `planning/plan_parts/13_partX.md` (`§66.9` line 789); `planning/plan_parts/12_partIX.md` (`§60.7` lines 731–733); `planning/plan_parts/14_partXI.md` (`§72.7`, `BD-331` line 1395, generator source `planning/plan_parts/gen_partXI/beads_c.txt` L102).
- **Category:** `architecture`
- **Severity:** `critical`
- **Rationale:** `09_partVI.md:1517–1518`, `:1559`, and `13_partX.md:789` state that `forl-warrant` (Layer **K**, M0) checks `GRD-CONDUCT-01` against `registries/tenants.toml` with `"forl-market supplies the region mapping"` (`forl-market` is Layer **E**, M1). Layer K cannot depend on Layer E (`L-1`), and an M0 crate cannot depend on an M1 crate. Moreover, `registries/tenants.toml` is absent from `12_partIX.md:731–733` (`registries/` layout), and `BD-331` (`14_partXI.md:1395`) depends only on `BD-229, BD-048` (`forl-src`) — omitting `BD-158` (`forl-warrant` full), `BD-032` (`forl-registry`), and `registries/tenants.toml` altogether. The clean architectural seam is data-only: `registries/tenants.toml` itself stores `(tenant_id, region_id)` rows using `RegionId` newtypes from `forl-types` (S0), parsed by `forl-registry` (S0) and read by `forl-warrant` (K) without any Cargo edge to `forl-market`; `forl-market` (E) or a CI cross-registry lint validates that every `region_id` in `tenants.toml` resolves in `forl-market`'s region table.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §47.5 One policy across rival real companies
-tenant per region; no shared policy"). **Owner (lead ruling, R1):** `forl-warrant` checks it at grant issuance
-against the per-region tenant registry `registries/tenants.toml`; `forl-market` supplies the region mapping. Policies trained only on public-lane data are still
+tenant per region; no shared policy"). **Owner (lead ruling, R1):** `forl-warrant` (K) checks it at grant issuance
+against `registries/tenants.toml` (parsed by `forl-registry`, S0, carrying `(TenantId, RegionId)` rows so `forl-warrant` takes no K → E edge to `forl-market`; CI validates `RegionId` values against `forl-market`'s region definitions). Policies trained only on public-lane data are still
@@ §47.9 IDs, failure modes and OPEN
-| GRD-CONDUCT-01 (new) | one policy or model digest per regional market of real competitors; checked by `forl-warrant` at grant issuance against `registries/tenants.toml` (regions from `forl-market`) | M2 (first real tenant) |
+| GRD-CONDUCT-01 (new) | one policy or model digest per regional market of real competitors; checked by `forl-warrant` (K) at grant issuance against `registries/tenants.toml` (S0 data; `RegionId`s cross-checked against `forl-market` in CI, no K → E edge) | M2 (first real tenant) |
```

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.9 Gates minted in other Parts
-| GRD-CONDUCT-01 | §47.5 | M2 (first real tenant) | I | One policy, grant envelope or gym-trained model digest per regional market of real competitors (OPEN-MKT-10 default) | second competing tenant refused | `forl-warrant`, at grant issuance against the per-region tenant registry `registries/tenants.toml`; `forl-market` supplies the region mapping (lead ruling, R1) |
+| GRD-CONDUCT-01 | §47.5 | M2 (first real tenant) | I | One policy, grant envelope or gym-trained model digest per regional market of real competitors (OPEN-MKT-10 default) | second competing tenant refused | `forl-warrant` (K), at grant issuance against `registries/tenants.toml` (S0 `RegionId` rows validated against `forl-market` in CI; no K → E edge) |
```

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §72.7 WP-M2-03 (also update planning/plan_parts/gen_partXI/beads_c.txt L102 `conductfirst`)
-| BD-331 | 1 | GRD-CONDUCT-01 before first real competing tenant *(conditional: pilot-signed)* | BD-229, BD-048 | Reject the second competing tenant's policy, grant envelope or trained model under the integrity gate; an isolated honest tenant passes. Pilot evidence and alternatives are recorded under the competition default. | gate refusal |
+| BD-331 | 1 | GRD-CONDUCT-01 before first real competing tenant *(conditional: pilot-signed)* | BD-229, BD-048, BD-158, BD-133 | Loads `registries/tenants.toml` (`RegionId` rows validated against `forl-market`'s regions in CI, with zero `forl-warrant → forl-market` Cargo edge) and verifies `forl-warrant::check()` rejects a second competing tenant's policy, grant envelope or trained model digest in the same region while an isolated honest tenant passes. Pilot evidence and alternatives are recorded under the competition default. | gate refusal authority |
```

*(Also add `tenants` to `12_partIX.md:731–733` in `R3-agy_1-23`.)*

---

### R3-agy_1-05 — Fix three Part XI execution-graph defects (`BD-001` Day-1 deadlock, `BD-096` bypassing `BD-281`, `BD-249` trigger/dependency mismatch)

- **Target:** `planning/plan_parts/14_partXI.md` (`§72.2` line 757, `BD-001` line 887, `BD-096` line 1080, `BD-097` line 1081, `BD-249` line 1448; generator sources `planning/plan_parts/gen_partXI/beads_a.txt` L3, L463, L467; `beads_c.txt` L207).
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:** Three concrete DAG errors stop Part XI from executing faithfully as written:
  1. **Day-1 deadlock in `BD-001`:** `BD-001` (`14_partXI.md:887`) is a Day-1 root that blocks `BD-021` (workspace skeleton) and transitively `BD-032` (`forl-registry`), yet its acceptance requires `"Test: the registry lint passes, and a planted Ruled row without an ADR fails."` No Cargo workspace or Rust registry lint exists until after `BD-001` closes. Matching `BD-018`'s pattern (`:905`), `BD-001` should validate `owner_rulings.toml` with a standalone schema-check script on Day 1 and hand the compiled Rust registry-lint test to `BD-032`.
  2. **`BD-096` bypasses `BD-281`:** `BD-281` (`14_partXI.md:953`) explicitly mandates `"Downstream beads consume this receipt, not BD-039's"`, yet `BD-096` (Spike B, `:1080`) still has `Depends on: BD-039, BD-025` — the only bead besides `BD-281` depending on `BD-039`. If `BD-028` fails and F-TOOL (`BD-040` → `BD-281`) activates, `BD-096` runs on a failed direct receipt from `BD-039` instead of the selected closure in `BD-281`.
  3. **`BD-249` trigger/dependency mismatch:** `BD-249` (`14_partXI.md:757, 1448`, `measured-miss`, M3) has `Depends on: BD-097, BD-129` while its trigger rule says `"Split as soon as BD-097 records the BET-06 miss or BD-130 records the latency miss ... NotTriggered only when both receipts show no miss"`. First, `BD-097` (`:1081`) says a BET-06 miss triggers `BD-249`'s first repair slice `"at once"` at M0, which is impossible while M1 `BD-129` blocks `BD-249`. Second, because `BD-130` is NOT in `BD-249`'s `Depends on:` list, when `BD-097` passes BET-06 at M0, `br` sees all of `BD-249`'s hard deps satisfied right after `BD-129` finishes — **before** `BD-130` runs — inviting premature `NotTriggered` closure.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §72.2 Conditional beads table (also update planning/plan_parts/gen_partXI/beads_c.txt L207 `simplex`)
-| BD-249 | `measured-miss` | BD-097, BD-130 | BD-097 (BET-06 miss) or BD-130 (latency miss) triggers; NotTriggered only when both receipts show no miss | held; not offered by the ready-set selector |
+| BD-249 | `measured-miss` | BD-097, BD-130 | BD-097 (BET-06 miss, executable once BD-129 lands) or BD-130 (M1 latency miss) triggers; NotTriggered is permitted only after both BD-097 and BD-130 close with no miss (enforced by BD-250's hard dep on BD-130 and the trigger selector holding BD-249 until BD-130 closes if BD-097 passed) | held; not offered by the ready-set selector |
@@ §72.7 WP-WK0-01 (also update planning/plan_parts/gen_partXI/beads_a.txt L3 `own`)
-| BD-001 | 0 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | — | `registries/owner_rulings.toml` exists with all 21 OPEN-OWN rows plus the owner-routed OPEN-DATA-03, OPEN-DEL-02/03 and OPEN-SEC-01 and OPEN-DEL-01; resolved OPEN-SEC-02 is an evidence-linked Superseded record; `docs/owner/packet.md` is generated from it and opens with the ruling queue (§69.2), dated asks first (OPEN-DATA-03 by 2026-12-15). Each row has question, options, fail-closed default (meta §6 as amended by FE-17 and FE-24), R1 alias where one exists, decide-by, recommendation, cost of the default, reversibility and the beads it blocks. Durable-output blockers 02, 04, 15, 17, 18, 19 are flagged. Delivery is recorded by role and UTC; every default is bound to a digest and marked in force until ADR. Test: the registry lint passes, and a planted `Ruled` row without an ADR fails. | human gate |
+| BD-001 | 0 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | — | `registries/owner_rulings.toml` exists with all 21 OPEN-OWN rows plus the owner-routed OPEN-DATA-03, OPEN-DEL-02/03 and OPEN-SEC-01 and OPEN-DEL-01; resolved OPEN-SEC-02 is an evidence-linked Superseded record; `docs/owner/packet.md` is generated from it and opens with the ruling queue (§69.2), dated asks first (OPEN-DATA-03 by 2026-12-15). Each row has question, options, fail-closed default (meta §6 as amended by FE-17 and FE-24), R1 alias where one exists, decide-by, recommendation, cost of the default, reversibility and the beads it blocks. Durable-output blockers 02, 04, 15, 17, 18, 19 are flagged. Delivery is recorded by role and UTC; every default is bound to a digest and marked in force until ADR. Test: a standalone Day-1 schema-check script validates `owner_rulings.toml` and fails on a planted `Ruled` row without an ADR; BD-032 binds the compiled `forl-registry` lint once the workspace exists. | human gate |
@@ §72.7 WP-M0-09 (also update planning/plan_parts/gen_partXI/beads_a.txt L463 `spclar`, L467 `spadr`)
-| BD-096 | 0 | Spike B: 365 solves of a 500 × 1,500 LP on each candidate cold backend (`fsci-opt`, `fmine-lp`; Clarabel 0.11.1 in scratch only) (FE-17, FE-18) | BD-039, BD-025 | Single thread; the same instances on every candidate, with QDLDL pinned explicitly for Clarabel. BET-06 falsifier on the best **admitted** backend: median or mean > 100 ms per solve (365 solves > 36.5 s) pulls the dual simplex forward (§66.3). `xtask check-deps` proves no production manifest links Clarabel. | perf receipt |
-| BD-097 | 0 | Spike verdict ADR with BET-02 and BET-06 records | BD-094, BD-096 | States measured numbers, the planning budget adopted and the solver backend for M1 (`fsci-opt`/`fmine-lp` unless OPEN-OWN-17 is ruled). A BET-06 miss triggers BD-249's first repair slice at once (FE-18), recorded by ADR, with WIP accounting following the re-registered feature phase (§70.2 rule 2). KILL-SP-TRACT is evaluated from M1 on, when its §67.2 predicate is observable (BD-213 and later exits). | gate human |
+| BD-096 | 0 | Spike B: 365 solves of a 500 × 1,500 LP on each candidate cold backend (`fsci-opt`, `fmine-lp`; Clarabel 0.11.1 in scratch only) (FE-17, FE-18) | BD-281, BD-025 | Single thread; the same instances on every candidate, with QDLDL pinned explicitly for Clarabel, built on BD-281's selected core closure (never BD-039 directly). BET-06 falsifier on the best **admitted** backend: median or mean > 100 ms per solve (365 solves > 36.5 s) pulls the dual simplex forward (§66.3). `xtask check-deps` proves no production manifest links Clarabel. | perf receipt |
+| BD-097 | 0 | Spike verdict ADR with BET-02 and BET-06 records | BD-094, BD-096 | States measured numbers, the planning budget adopted and the solver backend for M1 (`fsci-opt`/`fmine-lp` unless OPEN-OWN-17 is ruled). A BET-06 miss triggers BD-249's first repair slice as soon as BD-129 lands (FE-18), recorded by ADR, with WIP accounting following the re-registered feature phase (§70.2 rule 2). KILL-SP-TRACT is evaluated from M1 on, when its §67.2 predicate is observable (BD-213 and later exits). | gate human |
@@ §72.7 WP-M3-02 (also update planning/plan_parts/gen_partXI/beads_c.txt L207 `simplex`)
-| BD-249 | 3 | EPIC dual simplex repair on a measured miss; G-M3-SIMPLEX; KILL-M3-SOLVER *(conditional: measured-miss)* | BD-097, BD-129 | Split as soon as BD-097 records the BET-06 miss or BD-130 records the latency miss (the completed receipt is the trigger), even while M2 is open (FE-18, FE-04). G-M3-SIMPLEX: 1e−7 against the offline HiGHS oracle, ≥ 5× warm-start speedup over the admitted cold backend (§66.6; cold Clarabel only if OPEN-OWN-17 admits it), and the exact-rational rank check through BD-129; a comparison against unadmitted Clarabel may run in scratch and is recorded separately, never as the gate. KILL-M3-SOLVER keeps the admitted M1 backend (Clarabel only if OPEN-OWN-17 admitted it). | gate perf |
+| BD-249 | 3 | EPIC dual simplex repair on a measured miss; G-M3-SIMPLEX; KILL-M3-SOLVER *(conditional: measured-miss)* | BD-097, BD-129 | Split as soon as BD-097 records a BET-06 miss (once BD-129 is closed) or BD-130 records a latency miss, even while M2 is open (FE-18, FE-04); if BD-097 passed, hold BD-249 until BD-130 closes and resolve NotTriggered only when both BD-097 and BD-130 record no miss. G-M3-SIMPLEX: 1e−7 against the offline HiGHS oracle, ≥ 5× warm-start speedup over the admitted cold backend (§66.6; cold Clarabel only if OPEN-OWN-17 admits it), and the exact-rational rank check through BD-129; a comparison against unadmitted Clarabel may run in scratch and is recorded separately, never as the gate. KILL-M3-SOLVER keeps the admitted M1 backend (Clarabel only if OPEN-OWN-17 admitted it). | gate perf |
```

---

### R3-agy_1-06 — Decouple mandatory M4–M6 exit blockers from "observed, never blocking" `WP-M2-04` (`M2-PUBLIC`) beads

- **Target:** `planning/plan_parts/14_partXI.md` (`§70.17` lines 430–431, `WP-M2-04` lines 1410, 1415, `WP-M3-03` line 1455, `BD-315` line 1485, `BD-279` line 1570; generator sources `planning/plan_parts/gen_partXI/beads_c.txt` L140, L160, L270, L386); `planning/plan_parts/13_partX.md` (`§66.9` line 738).
- **Category:** `correctness`
- **Severity:** `critical`
- **Rationale:** `BD-242` (`14_partXI.md:423–431, 1425`) marks every `WP-M2-04` (`M2-PUBLIC`) bead (`BD-236`–`BD-241`, `BD-314`, `BD-332`) as **`observed: recorded if available, never blocks (FE-04)`**, specifically so M2 can exit to M3 even if M2′ slips or re-scopes under `§66.8`. Yet five beads outside `WP-M2-04` — including **two mandatory critical-path exit blockers** — hard-depend on `WP-M2-04`:
  1. `BD-315` (`G-INTEG-06`, M4) hard-depends on `BD-314` (`WP-M2-04`) and blocks `BD-262` → `BD-264` → `BD-268` (M4 exit) → `BD-274` (M5 exit) → `BD-288` (M6 exit). Worse, `BD-314` (IW-23 Tier-C internal reliability priors, `§21`) is not a public M2′ product at all — it belongs in M2 shared (`WP-M2-01`) or `WP-M4-01` immediately ahead of `BD-315`.
  2. `BD-279` (`G-M6-EXT`, M6, blocking `BD-288` M6 exit) hard-depends on `BD-240` (`WP-M2-04`, private leaderboard v1), so an unclosed M2′ leaderboard silently deadlocks M6 exit. `BD-279` certifies an external agent offline with `forl-verify` against the admitted M6 configuration (`BD-207`, `BD-278`) and needs `forl-arena`'s M2 confirmation lane (`BD-215`), not M2′'s private board (`BD-240`).
  3. `BD-255`, `BD-256`, `BD-258` (`WP-M3-03`) hard-depend on `BD-241`, `BD-239`, `BD-237` (`WP-M2-04`), dragging `WP-M2-04` into `WP-M3-03`'s `Prerequisite WPs` even though `BD-259` (M3 exit) does not depend on `BD-255`/`BD-256`/`BD-258`.
  4. `G-EMS-03` (`13_partX.md:738`, phase `M2`) is produced only by `BD-332` (`WP-M2-04`, observed at `BD-242`); `§66.9` should explicitly mark its phase `M2-PUBLIC` so readers know M2 shared exit does not require it.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §70.17 M2 exit inventory (regenerated by moving `iw23` BD-314 from WP-M2-04 to WP-M4-01 in beads_c.txt)
-| BD-314 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | observed: recorded if available, never blocks (FE-04) |
@@ §72.7 WP-M2-04 -> move BD-314 into WP-M4-01 ahead of BD-315 (update planning/plan_parts/gen_partXI/beads_c.txt L140 `iw23` WP membership and M2 exit `O` line)
-| BD-314 | 1 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | BD-069, BD-312, BD-146 | Each rate is `Reported`/`Transferred` with source, vintage and licence row (Tier C internal). "An emission event is not a failure": classification into failure modes is a reviewed step with two reviewers' agreement recorded. Liveness: a planted duplicate event (the same FIN/EPN and window reported twice) is deduplicated. Record source exposure denominators and censoring for each unit class; freeze held-out site/time partitions before scoring. | ingest study |
@@ §72.7 WP-M4-01 (place BD-314 here, preserving pinned id=314 and its deps BD-069, BD-312, BD-146)
+| BD-314 | 1 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | BD-069, BD-312, BD-146 | Each rate is `Reported`/`Transferred` with source, vintage and licence row (Tier C internal). "An emission event is not a failure": classification into failure modes is a reviewed step with two reviewers' agreement recorded. Liveness: a planted duplicate event (the same FIN/EPN and window reported twice) is deduplicated. Record source exposure denominators and censoring for each unit class; freeze held-out site/time partitions before scoring. | ingest study |
 | BD-315 | 1 | G-INTEG-06 upset and outage plausibility (M4) | BD-314, BD-260 | Freeze §66.9's unit-class evidence bands, exposure denominators and input/target split before running held-out simulated outages. Require the ×10 rate negative control to fail and the independently generated in-band control to pass. Report Internal; a miss keeps Reliability/turnaround claims ModelConditional and marked promotion closed. | gate study |
@@ §72.7 WP-M6-01 (also update planning/plan_parts/gen_partXI/beads_c.txt L386 `ext6`: replace `leader` with `g_gym05`)
-| BD-279 | 4 | G-M6-EXT | BD-207, BD-240, BD-278 | ≥ 1 external agent certified offline by `forl-verify` against the admitted M6 configuration (§66.6); the verifier and bundle evidence are recorded, and a tampered control bundle is rejected (607). | gate |
+| BD-279 | 4 | G-M6-EXT | BD-207, BD-215, BD-278 | ≥ 1 external agent certified offline by `forl-verify` against the admitted M6 arena configuration (§66.6; decoupled from M2′ private board BD-240 so M2-PUBLIC remains non-blocking); the verifier and bundle evidence are recorded, and a tampered control bundle is rejected (607). | gate |
```

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.9 Gates minted in other Parts
-| G-EMS-03 | §19.10 | M2 | R | Hindcast: archetype Subpart Y totals per source class fall inside the RY2023 public distribution for comparable facilities, with declared inputs and a negative control (OPEN-OWN-20 default) | archetype emissions `ModelledUncalibrated` | forl-emissions, forl-archetype |
+| G-EMS-03 | §19.10 | M2-PUBLIC | R | Hindcast: archetype Subpart Y totals per source class fall inside the RY2023 public distribution for comparable facilities, with declared inputs and a negative control (OPEN-OWN-20 default) | archetype emissions `ModelledUncalibrated` | forl-emissions, forl-archetype |
```

*(Note: In `WP-M3-03`, either split `BD-255`/`BD-256`/`BD-258` into a separate `WP-M3-05` public-continuation WP or note explicitly in `WP-M3-03` that those three optional M3 beads follow `WP-M2-04` without blocking `BD-259`.)*

---

## High-Severity Proposals

### R3-agy_1-07 — Reconcile dropped `fs-voi` runtime baseline & M2 VOI gate across Parts II, V, IX, X, and XI

- **Target:** `planning/plan_parts/02_partII.md` (`§11.7` lines 954–957); `planning/plan_parts/08_partV.md` (`§35.6` lines 494–496, `§35.12` line 614); `planning/plan_parts/12_partIX.md` (`§59.3` `FD-17` line 522, `§60.3` `forl-baselines` line 644); `planning/plan_parts/13_partX.md` (`§66.5` / `§66.9`); `planning/plan_parts/14_partXI.md` (`§70.17` line 593, `BD-330` line 1383, generator source `beads_c.txt` & `tmpl.md`).
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:** Round 2 (`R2-cc_2-17`) required scoring `fs_voi::heuristic_choice` as the M2 information-purchase baseline in Parts II (`02_partII.md:954–957`) and V (`08_partV.md:494–496, 614`) with a named M2 gate (`"§11.7 VOI gate"`), deferring `"Runtime adoption is for §59 (API stability not checked [U])"`. That handoff never landed in Parts IX, X, or XI: `FD-17` (`12_partIX.md:522`) still pins `fs-voi` as **`dev`-only in `forl-vv`**, `forl-baselines` (`12_partIX.md:644`) has no `fs-voi` dep, `§66` has no gate row for the M2 VOI gate, and `14_partXI.md` has no producer bead. The cleanest zero-API-risk settlement keeps `fs-voi` dev-only in `forl-vv` (`FD-17` unchanged), implements the uncertainty-proportional rule in `forl-baselines` parity-checked against dev `fs_voi::heuristic_choice` in `forl-vv`, mints canonical gate ID `G-GYM-11` (M2, K) in `§66.9`, and wires it into `BD-330` (`M2 shared`).
- **Proposed Change:**

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §11.7 The value of information
-consumes `fs-voi` twice. (1) As a dev conformance oracle in `forl-vv` (FD-17 pattern), it checks FORL's flip and EOL
-arithmetic on the Gaussian subset of cards. (2) Its heuristic rule is a scored gym baseline for information purchases.
-**Gate (M2):** VOI-directed purchases beat the uncertainty-proportional baseline at the MDE, or no VOI-skill claim is
-made. Runtime adoption is for §59 (API stability not checked **[U]**).
+consumes `fs-voi` twice. (1) As a dev conformance oracle in `forl-vv` (FD-17), it checks FORL's flip and EOL
+arithmetic on the Gaussian subset of cards. (2) `forl-baselines` implements the uncertainty-proportional heuristic rule
+(parity-checked against dev `fs_voi::heuristic_choice` in `forl-vv`, keeping `fs-voi` dev-only under FD-17 so no
+unverified FS L4 API enters the runtime closure) as a scored M2 gym baseline for information purchases. **Gate
+(G-GYM-11, M2, §66.9):** VOI-directed purchases beat the uncertainty-proportional baseline at the MDE, or no VOI-skill
+claim is made.
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §35.12 Phases
-| M2 | Ops seats (UnitEngineer, Logistics, Scheduler daily); `forl-policy` compilation to the four artifacts; frozen-policy mode; the `fs_voi::heuristic_choice` information-purchase baseline scored (§35.6, §11.7) | BET-10; §11.7 VOI gate |
+| M2 | Ops seats (UnitEngineer, Logistics, Scheduler daily); `forl-policy` compilation to the four artifacts; frozen-policy mode; the uncertainty-proportional information-purchase baseline (parity-checked against dev `fs_voi::heuristic_choice`, FD-17) scored (§35.6, §11.7) | BET-10; G-GYM-11 |
```

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.9 Gates minted in other Parts
 | G-GYM-10 | §35.9 | M1 | K | Handoff round-trip liveness: §43.6's card runs end to end in the gym (batch, `HandoffResolved` wake, reply, effect) without blocking; a planted blocking-wait seat is caught | M1 gym exit blocked | forl-gym |
+| G-GYM-11 | §11.7, §35.6 | M2 | K | Information-purchase VOI baseline: VOI-directed purchases beat the uncertainty-proportional baseline (parity-checked against dev `fs_voi::heuristic_choice`, FD-17) at the declared MDE with identical options, cost, delay and budgets; a zero-VOI constant-purchase foil fails | no VOI-skill claim | forl-baselines, forl-vv |
```

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §70.17 Gate-to-producer index (also update `beads_c.txt` `m2records` `gate=` and `tmpl.md`)
-| M2 shared | G-VV-RG1-01:M2, G-VV-RG1-03:M2, G-VV-RG2-02:M2, G-VV-RG2-04:M2, G-VV-RG5-03:M2, G-VV-RGX-03:M2, G-VV-RGX-06:M2, G-TANK-03, G-HSE-04, G-CON-01, G-CON-02, G-SR-TWIN:M2, G-SG-01:M2 | BD-330 | Per-arm verdict; scoped only where registered |
+| M2 shared | G-VV-RG1-01:M2, G-VV-RG1-03:M2, G-VV-RG2-02:M2, G-VV-RG2-04:M2, G-VV-RG5-03:M2, G-VV-RGX-03:M2, G-VV-RGX-06:M2, G-TANK-03, G-HSE-04, G-CON-01, G-CON-02, G-SR-TWIN:M2, G-SG-01:M2, G-GYM-11 | BD-330 | Per-arm verdict; scoped only where registered |
```

---

### R3-agy_1-08 — Close ghost/desynced gates (`G-INTEG-06`, `G-WAR-07`) and repair `gen_partXI/gen.py` + `check_gates.py` blind spots

- **Target:** `planning/plan_parts/05_partIII_c.md` (`§21.12` line 716, `§21.13` lines 728–734); `planning/plan_parts/13_partX.md` (`§66.7` line 696); `planning/plan_parts/14_partXI.md` (`§70.17` lines 499, 627; generator sources `planning/plan_parts/gen_partXI/gen.py` L38–43, `tmpl.md` L261–395, `beads_c.txt` `m5records`; checker `planning/plan_parts/check_gates.py` L15–16, L60, L73, L87).
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:** Four coupled gate-registration gaps left by Round 2 prevent automated gate verification from catching regressions:
  1. **`G-INTEG-06` missing from its cited home:** `13_partX.md:751` cites `G-INTEG-06 | §21.13 (R2)` and `BD-315` makes it an M4 exit gate, yet `05_partIII_c.md` `§21.12`–`§21.13` (`:716, 728–734`) never mentions `G-INTEG-06` (and `:716` still writes un-split `G-M4-CALIB` instead of ADR-028's `G-M4-CALIB-MECH`/`-CLAIM`).
  2. **`G-WAR-07` double-listed in `§66` and absent from `§70.17`:** `13_partX.md:696` lists `G-WAR-07` in `§66.7` as an alias of `G-MKT-07`, while `13_partX.md:779` registers it as a standalone M5 row in `§66.9`. `BD-336` (`14_partXI.md:1537`) runs `G-WAR-07` in its prose, yet `§70.17` (`14_partXI.md:627`) omits `G-WAR-07`.
  3. **`gen_partXI/gen.py` ignores `gate=` flags:** `14_partXI.md:499` states `"The index binds the gate keys in the bead sources to the phase and pinned producer"`, yet `gen.py:38–43` discards `fl.get("gate")` (leaving 127 `gate=` annotations in `beads_{a,b,c}.txt` unchecked!) while `tmpl.md:266–395` hardcodes the `§70.17` index by hand.
  4. **`check_gates.py` blind spots:** `check_gates.py` silently skips (a) all M2–M6 gates (`ORDER[p] <= ORDER['M1']`, L87), (b) `G-WS-01` (`commit 1`) and `G-SEC-02` (`before M2-PILOT`) (`if not ph: continue`, L60), (c) `WP-M2-03` (`M2-PILOT`) and `WP-M2-04` (`M2-PUBLIC`) WP headers (L73 regex expects `M\d′?[;)]`), (d) `PK-10`, `W-4`, `PD-*`, and lowercase suffixes `G-SP-03a`/`G-SP-03b` (L16 regex strips `a`/`b`), and (e) mis-phases `G-M4-CALIB-CLAIM` (`from M4`) as `M3` via `HEAD_PHASE['66.6']` (L15).
- **Proposed Change:**

```diff
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ §21.12 Decision classes, seats and phases
-| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..05; G-M4-SCHED; G-M4-CAP; G-M4-CALIB |
+| M4 | `forl-integrity` (cards for the `RateForm` set; §21.6 alloy packs after OPEN-OWN-02), RBI with user tables, IOW, IW-08 turnaround studio; FOIL-1 joins Reliability batteries (FE-16); `forl-capital` and the CapitalAllocator seat (FE-26); marked Reliability seasons after the four FE-21 checks | G-INTEG-01..06; G-M4-SCHED; G-M4-CAP; G-M4-CALIB-MECH (and open G-M4-CALIB-CLAIM, ADR-028) |
@@ §21.13 Invariants, gates, kills and refusals
 | G-INTEG-05 | Mark–IW-27 agreement on every Reliability promotion candidate | M4 |
+| G-INTEG-06 | Upset and outage plausibility (R2): simulated unit-class unplanned-event rates fall inside preregistered public-record bands built from IW-23 priors (TCEQ ST-25, SCAQMD ST-21, BAAQMD ST-17/-18, NRC FED-26; Tier C internal) with unit-exposure denominators, pinned holdouts and a ×10-rate negative control; precondition for marked Reliability/turnaround claims and dependent Capital claims (§66.9) | M4 |
```

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.7 Retired, merged and alias ids
-| `G-WAR-07` | alias | the liveness arm of G-MKT-07 (§47.6 defines it; §33.5 runs the diagnostics) |
+| `G-WAR-07` | named arm (registered in §66.9) | two-directional liveness arm of G-MKT-07 (§47.6 defines it; §33.5 runs the diagnostics; both listed in §70.17 on BD-336) |
```

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §70.17 Gate-to-producer index (also generate this table from `gate=` in gen_partXI/gen.py, add G-WAR-07 to `m5records` in beads_c.txt, and extend check_gates.py to WK0–M6)
-| M5 | G-MKT-05:M5, G-MKT-07 | BD-336 | Pass |
+| M5 | G-MKT-05:M5, G-MKT-07, G-WAR-07 | BD-336 | Pass |
```

---

### R3-agy_1-09 — Remove direct single-bead self-contradiction in `BD-017` on `G-M0-FIDELITY`

- **Target:** `planning/plan_parts/14_partXI.md` (`§72.7`, `BD-017` line 904; generator source `planning/plan_parts/gen_partXI/beads_a.txt` L71–73).
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:** Round 2 (`R2-cc_3-16`) appended `"Record the reviewer arm Pending if either reviewer is unavailable; the fidelity gate remains independently evaluable."` directly after the pre-R2 sentence `"With fewer than two, G-M0-FIDELITY stays open; absence never fires KILL-M0-1."` Those two adjacent sentences directly contradict each other on whether missing reviewers block `G-M0-FIDELITY`. `13_partX.md:571`, `14_partXI.md:1104` (`BD-104`), and `tmpl.md:245` (`OPEN-DEL-03`) all settle that `G-M0-FIDELITY` remains independently evaluable while the reviewer arm stays `Pending`.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §72.7 WP-WK0-01 (also update planning/plan_parts/gen_partXI/beads_a.txt L71–73 `revrec`)
-| BD-017 | 1 | Two independent external reviewers for KILL-M0-1's no-lift arm (OPEN-DEL-03) *(exempt: outreach)* | — | Two reviewers with refining-data background who did not build the site table, recorded by role; written protocol (blind release; "lift over EIA/EDGAR" question). With fewer than two, G-M0-FIDELITY stays open; absence never fires KILL-M0-1. Record the reviewer arm Pending if either reviewer is unavailable; the fidelity gate remains independently evaluable. | human |
+| BD-017 | 1 | Two independent external reviewers for KILL-M0-1's no-lift arm (OPEN-DEL-03) *(exempt: outreach)* | — | Two reviewers with refining-data background who did not build the site table, recorded by role; written protocol (blind release; "lift over EIA/EDGAR" question). Absence never fires KILL-M0-1: record the reviewer arm Pending if either reviewer is unavailable, while G-M0-FIDELITY remains independently evaluable on reader parity and blind fidelity (§66.3, OPEN-DEL-03). | human |
```

---

### R3-agy_1-10 — Sync `BET-05` falsifier across Part III-a and `BD-157`, and fix broken `(§23)` citation in Part I

- **Target:** `planning/plan_parts/01_part0_partI.md` (`§3` line 562); `planning/plan_parts/03_partIII_a.md` (`§13.6` line 229); `planning/plan_parts/14_partXI.md` (`§72.7`, `BD-157` line 1226; generator source `planning/plan_parts/gen_partXI/beads_b.txt` L280–282).
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:** Round 2 (`R2-cc_2-19`) froze `BET-05`'s falsifier as `< 0.5 wt% or > 5 wt%` (median absolute monthly yield gap over eligible cuts, with thresholds and `gap_free` handling frozen in `StudyDecl`) in `01_part0_partI.md:562` and `06_partIII_d.md:188`. Three regressions survived: (1) `01_part0_partI.md:562` points to `(§23)` (People/Workforce) instead of `(§24.6)`; (2) `03_partIII_a.md:229` still gives the pre-R2 qualitative falsifier `≪ 1% or ≫ 5%`; (3) `BD-157` (`14_partXI.md:1226`) still encodes `≪ 1% or ≫ 5% falsifies`, so the executing bead tests the wrong threshold.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §3 Bets
-| BET-05 | A planner fitted from a truth DOE shows industrial-like gaps (1–3 wt% on monthly yields) | **DESIGN.** Median absolute monthly yield gap (planner vs truth, wt% by cut, over the M1 worlds at nominal) < 0.5 wt% or > 5 wt%. Freeze thresholds and the eligible cuts, including treatment of `gap_free` units, in `StudyDecl` before the DOE runs (§23) | M1 | Refit the planner DOE; gap seasons unscored until in band | BET-SP-4 |
+| BET-05 | A planner fitted from a truth DOE shows industrial-like gaps (1–3 wt% on monthly yields) | **DESIGN.** Median absolute monthly yield gap (planner vs truth, wt% by cut, over the M1 worlds at nominal) < 0.5 wt% or > 5 wt%. Freeze thresholds and the eligible cuts, including treatment of `gap_free` units, in `StudyDecl` before the DOE runs (§24.6) | M1 | Refit the planner DOE; gap seasons unscored until in band | BET-SP-4 |
```

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ §13.6 Sealed truth, observation and the fitted planner
-certificate cannot identify is labelled `by_design_unidentifiable` and is never scored as agent skill. BET-05
-(T-SP-GAP) says the fitted planner shows 1–3 wt% monthly yield gaps. Its falsifier is gaps ≪ 1% or ≫ 5% at M1
-(RR6: ±1–2 wt% tuned, 5–10 wt% untuned).
+certificate cannot identify is labelled `by_design_unidentifiable` and is never scored as agent skill. BET-05
+(T-SP-GAP) says the fitted planner shows 1–3 wt% monthly yield gaps. Its falsifier (§3, §24.6) is a median absolute
+monthly yield gap < 0.5 wt% or > 5 wt% at M1, with eligible cuts and `gap_free` treatment frozen in `StudyDecl` before
+the DOE runs (RR6: ±1–2 wt% tuned, 5–10 wt% untuned).
```

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §72.7 WP-M1-07 (also update planning/plan_parts/gen_partXI/beads_b.txt L280–282 `bet05`)
-| BD-157 | 2 | BET-05: industrial-like planner gaps | BD-147, BD-149 | Monthly yield gaps at nominal fall in 1–3 wt%; ≪ 1% or ≫ 5% falsifies. | study |
+| BD-157 | 2 | BET-05: industrial-like planner gaps | BD-147, BD-149 | Monthly yield gaps at nominal fall in 1–3 wt%; median absolute monthly yield gap < 0.5 wt% or > 5 wt% falsifies, with eligible cuts and `gap_free` unit handling frozen in `StudyDecl` before the DOE runs (§3, §24.6). | study |
```

---

### R3-agy_1-11 — Resolve three-way `UnitKind` enum contradiction (22 vs 23 vs 25 variants)

- **Target:** `planning/plan_parts/04_partIII_b.md` (`§16.2.1` lines 35–42, `§16.2.8` line 178, `§17.11` lines 636–638); `planning/plan_parts/12_partIX.md` (`§60.3` `forl-unitops` line 617).
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:** The plan specifies three conflicting variant sets for the core `forl-unitops::UnitKind` enum:
  1. `04_partIII_b.md:35–42` lists **22** variants and says `"Desalter, gas plants and polymerization have no kind; §16.3, §16.7 and §17.11 carry them as composite sub-cards of a parent unit (OPEN-PS-01)."`.
  2. `04_partIII_b.md:178, 636–638` states **23** variants (`Poly` added by lead ruling, while Desalter and GasPlant remain sub-cards).
  3. `12_partIX.md:617` (`forl-unitops`) declares **25** `UnitKind`s: `"25 UnitKinds by rung (R1's 22 plus Desalter, GasPlant, Poly, DESIGN, lead ruling)"`.
  Because `UnitKind` enters durable `UnitId` / `UnitCardId` / `RungAdmission` schemas (`03_partIII_a.md:197`, `BD-107`), an implementing agent cannot tell whether `Desalter` and `GasPlant` are enum variants or sub-cards. Adopt Part IX's 25-variant lead ruling in `§16.2.1` and `§17.11` (noting Desalter and GasPlant still attach structurally to CDU/FCC flowsheets).
- **Proposed Change:**

```diff
--- a/planning/plan_parts/04_partIII_b.md
+++ b/planning/plan_parts/04_partIII_b.md
@@ §16.2.1 Identity
-**16.2.1 Identity.** R1 §4.4 fixes `UnitKind` = `Cdu Vdu Fcc Hcu Ht Reformer Isom Alky Coker Visb Sda Smr Psa Sru
-Tgtu Amine Sws Lube AsphaltBlow Tank Header Flare`. A unit instance is `UnitId` = `<site_uid>/<KIND>-<n>` (for example
+**16.2.1 Identity.** `UnitKind` has 25 variants (R1 §4.4's 22 plus `Desalter`, `GasPlant`, `Poly` per lead ruling on
+OPEN-PS-01, matching §60.3): `Cdu Vdu Desalter GasPlant Fcc Hcu Ht Reformer Isom Alky Poly Coker Visb Sda Smr Psa Sru
+Tgtu Amine Sws Lube AsphaltBlow Tank Header Flare`. A unit instance is `UnitId` = `<site_uid>/<KIND>-<n>` (for example
@@ §16.2.1 Identity
-Wastewater})`. **DESIGN (proposal).** Desalter, gas plants and polymerization have no kind; §16.3, §16.7 and §17.11
-carry them as **composite sub-cards** of a parent unit (OPEN-PS-01).
+Wastewater})`. In flowsheets, `Desalter` and `GasPlant` instances (§16.3, §16.7) still compose structurally with their
+parent CDU/FCC units while carrying first-class `UnitKind` identities for passports and rung admission.
@@ §17.11 Polymerization
-**DESIGN:** L0 disclosed vector with element closure, all values [U] until sourced. R1's `UnitKind` has none; the lead
-accepted `Poly` as a DESIGN addition (OPEN-PS-01), pending Part IX's `UnitKind` table. No M1 archetype includes the
+**DESIGN:** L0 disclosed vector with element closure, all values [U] until sourced. `Poly` is a `UnitKind` variant in
+§16.2.1 and §60.3 (lead ruling on OPEN-PS-01). No M1 archetype includes the
```

---

### R3-agy_1-12 — Fix `CrudeValuationCard` LN-1/LN-2 lane-promotion violation and deduplicate §15.8 vs §52.2 schemas

- **Target:** `planning/plan_parts/03_partIII_a.md` (`§15.8` lines 1058–1073, `§15.10` line 1186); `planning/plan_parts/10_partVII_appI.md` (`§52.2` lines 1390–1398).
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:** Two defects intersect on `CrudeValuationCard`:
  1. **Type and lane-invariant bug in `§15.8`:** `03_partIII_a.md:1072` declares `pub evidence: EvidenceClass, // ArchetypeSimulated until G-M1-REVEALED-SLATE passes`, and `:1186` writes `"the CVC's evidence class stays ArchetypeSimulated until the gate passes"`. First, `ArchetypeSimulated` is an `EvidenceLane` (`02_partII.md:190`), not an `EvidenceClass`. Second, `LN-1`/`LN-2` (`INV-RET-12`, `02_partII.md:197–201`) require an archetype's lane to remain `ArchetypeSimulated` **forever** — passing `G-M1-REVEALED-SLATE` promotes a separate `validation: CvcValidation` field (as `10_partVII_appI.md:1395` correctly models), never strips `ArchetypeSimulated`.
  2. **Divergent duplicate structs:** `03_partIII_a.md:1058–1073` (with R2 fields `window`, `committed`, `resolve`, `terms`, `controls`, `rank`, `integrity`, `fouling`) and `10_partVII_appI.md:1391–1397` (pre-R2 fields `marker`, `BindingConstraint`, `CompatibilityVerdict`, `robustness`, `validation`, `rights`, `no_authority`) both declare `pub struct CrudeValuationCard` with incompatible field sets. Give `CrudeValuationCard` one canonical home in `§15.8` (including `lane`, `validation`, `robustness`, `rights`, `no_authority`) and make `§52.2` a public-view pointer referencing `§15.8`.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ §15.8 CrudeValuationCard
-    pub resolve: Vec<ResolvingAction>,                 // when Unresolved: PriceTo{d_resolve} | Purchase(InfoPurchase)
-                                                       // | Resize{kbbl} | DeferTo{window}, each with EVSI or Δheadroom
-    pub evidence: EvidenceClass,                       // ArchetypeSimulated until G-M1-REVEALED-SLATE passes
+    pub resolve: Vec<ResolvingAction>,                 // when Unresolved: PriceTo{d_resolve} | Purchase(InfoPurchase)
+                                                       // | Resize{kbbl} | DeferTo{window}, each with EVSI or Δheadroom
+    pub robustness: RobustnessVerdict,                 // §51.3: ArchetypeRobust | ModelConditional
+    pub lane: EvidenceLane,                            // permanent: ArchetypeSimulated on public archetypes (LN-1/LN-2)
+    pub validation: CvcValidation,                     // Unvalidated | RevealedSlatePassed { test } (G-M1-REVEALED-SLATE)
+    pub rights: RightsLabel, pub no_authority: NoAuthorityFlags, // single home of CrudeValuationCard; §52.2 projects it
 }
@@ §15.10 Failure modes
-- *Archetype-as-fact (meta risk 1):* the CVC's evidence class stays `ArchetypeSimulated` until the gate passes.
+- *Archetype-as-fact (meta risk 1):* the CVC's `lane` stays `ArchetypeSimulated` permanently (LN-1/LN-2); passing `G-M1-REVEALED-SLATE` updates only `validation: CvcValidation` (`Unvalidated → RevealedSlatePassed`).
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ §52.2 The crude-valuation card
-```rust
-pub struct CrudeValuationCard {
-    card_id: Digest32, site_uid: SiteUid, archetype: ArchetypeId, grade: GradeToken, assay: AssayRevisionId,
-    marker: GradeToken, p_star: Band<UsdPerBbl>, binding: Vec<BindingConstraint>,
-    compatibility: CompatibilityVerdict, robustness: RobustnessVerdict,
-    lane: EvidenceLane /* ArchetypeSimulated */, validation: CvcValidation /* Unvalidated | RevealedSlatePassed{test} */,
-    as_known_at: SimTimeNs, rights: RightsLabel, no_authority: NoAuthorityFlags,
-}
-```
+`CrudeValuationCard` has its single canonical definition in Part III `§15.8` (including `window`, `committed`,
+`terms`, `resolve`, `robustness`, permanent `lane = ArchetypeSimulated`, `validation: CvcValidation`, `rights` and
+`no_authority`). Public exports in `forl-public` project that struct through `PublicationGuard` (§52.5), pinning
+`archetype: ArchetypeId`, `assay: AssayRevisionId` and the benchmark `marker: GradeToken` on the rendered view.
```

---

### R3-agy_1-13 — Add missing Cargo dependencies in `§60.3` for `forl-unitops` (`ConstraintPassport`) and `forl-arena` (`runtime`, `wire`)

- **Target:** `planning/plan_parts/12_partIX.md` (`§60.3` lines 617, 657); `planning/plan_parts/09_partVI.md` (`§42.4` lines 503–516).
- **Category:** `architecture`
- **Severity:** `high`
- **Rationale:** Two crate rows in `12_partIX.md` `§60.3` cannot compile the code the plan assigns to them:
  1. **`forl-unitops` (K3, `12_partIX.md:617`):** Owns `ConstraintPassport` (`09_partVI.md:503–516`), whose fields include `owner: SeatRole`, `evidence: KnowledgeRef`, `consumers: Vec<ModelRef>`, and `dual: Option<DualRange>`. Yet `forl-unitops` lists FORL deps `stream, thermo-bridge, assay, claim` — no dependency on `forl-gym-contract` (K1, where `SeatRole` and `KnowledgeRef` live) or `forl-plan` (K3, where dual range types live). Adding `gym-contract` (K1 → K3 is valid under `§60.2`!) to `forl-unitops` and housing `DualRange` / `ModelRef` in `forl-gym-contract` (or `forl-types`) closes this cleanly with zero cycles.
  2. **`forl-arena` (V, `12_partIX.md:657`):** Runs `ScenarioVaultRegion` with `Cx::random_bytes` (`§58.4`, `BD-183`) and serves out-of-process confirmation `ActorPort` over RPC (`§40.2`, `§63.6`), yet its FORL deps (`gym, world, marks, baselines, calib, store`) omit `runtime` and `wire`.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.3 The crate table
-| forl-unitops | K | Pipestill | `UnitKernel`; 25 `UnitKind`s by rung (R1's 22 plus `Desalter`, `GasPlant`, `Poly`, DESIGN, lead ruling); `ConstraintPassport` | stream, thermo-bridge, assay, claim | — | M1; M2 test-only `oracle-only` (§56), gated on FD-06/07 admission. The dev harness composes the PR bridge and FD-07's admitted adapter without a backward workspace dependency or a runtime edge to the heavy worker | 25–40 |
+| forl-unitops | K | Pipestill | `UnitKernel`; 25 `UnitKind`s by rung (R1's 22 plus `Desalter`, `GasPlant`, `Poly`, DESIGN, lead ruling); `ConstraintPassport` (`SeatRole`, `KnowledgeRef`, `ModelRef`, `DualRange` from `gym-contract`) | stream, thermo-bridge, assay, claim, gym-contract | — | M1; M2 test-only `oracle-only` (§56), gated on FD-06/07 admission. The dev harness composes the PR bridge and FD-07's admitted adapter without a backward workspace dependency or a runtime edge to the heavy worker | 25–40 |
@@ §60.3 The crate table
-| forl-arena | V | Shakedown | battery server, sealed key, confirmation seeds, leaderboards | gym, world, marks, baselines, calib, store | — | M1 dev lane plus the sealed G-Q001 confirmation slice (BD-183); M2 confirmation lane (`confirmation`) | 8–12 |
+| forl-arena | V | Shakedown | battery server, sealed key, confirmation seeds, leaderboards | gym, world, marks, baselines, calib, store, runtime, wire | — | M1 dev lane plus the sealed G-Q001 confirmation slice (BD-183); M2 confirmation lane (`confirmation`) | 8–12 |
```

---

### R3-agy_1-14 — Sync R2 verb/CLI-path/class additions (`forl doctor`, `schema --policy-catalog`, `effect_prepare`, `DC-CAT-TA-TIME`)

- **Target:** `planning/plan_parts/09_partVI.md` (`§41.3` lines 142–143, `§41.5` line 224, `§41.11` line 397); `planning/plan_parts/02_partII.md` (`§12.6` lines 1098–1103); `planning/plan_parts/01_part0_partI.md` (`§1.8` line 392).
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:** Four surface/class inconsistencies introduced or left incomplete by Round 2 violate `INV-SG-3` (every cited CLI command/verb exists in `verbs.toml` with matching `cli_path`):
  1. `forl doctor` / `forl doctor --rulings` is invoked as a top-level command in Parts IX, X, and XI (`12_partIX.md:748`, `13_partX.md:759`, `14_partXI.md:1093`), yet `doctor` sits in cluster `orient` (`09_partVI.md:169`), whose default `cli_path` is `forl orient doctor` because `§41.3` (`:142–143`) lists exceptions only for `base`, `ask`, `Admin`, and `Dispatch`. Declare `doctor` explicitly as `cli_path = ["doctor"]`.
  2. `08_partV.md:440` (`R2-agy_1-08`) adds `schema --class <DC> --policy-catalog` so standing-order authors discover legal channels/actuators/triggers before hitting 711, yet `09_partVI.md:397` (`G-SG-01` cold-start arm) omits `--policy-catalog`.
  3. `02_partII.md:1098–1103` (`R2-cc_2-12`) still writes `(DESIGN; proposed)` and names the verb `prepare effect` instead of canonical `effect_prepare` (failing `INV-SG-3`).
  4. `DC-CAT-TA-TIME` (added in R2 to `§21.11`, `§32.5`, `§35.2`, `§44.6`) is missing from `01_part0_partI.md:392` (`§1.8` Domain 8) and `09_partVI.md:224` (`§41.5` Reliability seat).
- **Proposed Change:**

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §41.3 Verb registry
-default is `forl <clusters[0]> <kebab(name)>` (base verbs `forl <kebab(name)>`); `ask` declares
-`["ask", kebab(kind)]`; Admin and Dispatch rows declare their own (`repair apply`, `grant sign`, `warrant release`).
+default is `forl <clusters[0]> <kebab(name)>` (base verbs `forl <kebab(name)>`); `ask` declares
+`["ask", kebab(kind)]`; `doctor` declares `["doctor"]` (M0 CLI parity, §60.8); Admin and Dispatch rows declare their
+own (`repair apply`, `grant sign`, `warrant release`).
@@ §41.5 Clusters and focus (seat table)
-| Reliability | `observe` | DC-WO, DC-DEFER, DC-CAT-TA |
+| Reliability | `observe` | DC-WO, DC-DEFER, DC-CAT-TA, DC-CAT-TA-TIME |
@@ §41.11 Invariants, gates, bets and kills
-| — (cold-start arm of G-SG-01, R2-agy_1-08) | The fresh agent sees only `robot_docs` and `schema --class <DC>` (no external prose). `card_draft --dry-run` and `policy_draft --test-replay <window>` run pre-flight without consuming a wake. Pass: median preventable schema, 707 or 711 refusals ≤ 1 per task, recorded beside the arm's score; a `policy_draft --test-replay` fixture catches a 711 before `AgentMove::Order` | M1 (`card_draft --dry-run`), M2 (`--test-replay`, with `forl-policy`) |
+| — (cold-start arm of G-SG-01, R2-agy_1-08) | The fresh agent sees only `robot_docs` and `schema --class <DC> [--policy-catalog]` (no external prose; `--policy-catalog` returns legal channels, actuators, mandatory critical triggers and `cost_bound` per §35.4). `card_draft --dry-run` and `policy_draft --test-replay <window>` run pre-flight without consuming a wake. Pass: median preventable schema, 707 or 711 refusals ≤ 1 per task, recorded beside the arm's score; a `policy_draft --test-replay` fixture catches a 711 before `AgentMove::Order` | M1 (`card_draft --dry-run`), M2 (`--test-replay`, with `forl-policy`) |
```

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §12.6 Imported text, LLM extractions, agent proposals and external submissions
-**Numbers in agent-authored text (DESIGN; proposed).** Free text an agent writes (a card rationale, a handoff, a
-sitrep note, an investigation summary) states a quantity only as a claim reference, `{clm:7f3a}`, which the surface
-renders with its value, unit, floor and anchor. A bare numeral with a unit or currency in agent text renders quoted
-and marked `Assertion{Proposed}`. In a decisive sentence, an uncited quantity blocks `prepare effect` with a
+**Numbers in agent-authored text (DESIGN).** Free text an agent writes (a card rationale, a handoff, a
+sitrep note, an investigation summary) states a quantity only as a claim reference, `{clm:7f3a}`, which the surface
+renders with its value, unit, floor and anchor. A bare numeral with a unit or currency in agent text renders quoted
+and marked `Assertion{Proposed}`. In a decisive sentence, an uncited quantity blocks `effect_prepare` with a
```

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §1.8 Coverage matrix
-| 8 | Reliability and maintenance | work orders; deferral; PM/PdM; inspections; RBI; corrosion and damage mechanisms; fouling; catalyst life and change-outs; spares; turnaround scope, timing and execution | weekly → multi-year (Reliability) | Reliability, UnitEngineer, CapitalAllocator | DC-WO, DC-DEFER (A1), DC-CAT-TA | §21, §32 | M1 sealed damage slots, diagnostic only (IW-01, DR-04) → M4 mechanism cards, RBI/IOW, turnarounds; marked seasons after the four checks (FE-21) |
+| 8 | Reliability and maintenance | work orders; deferral; PM/PdM; inspections; RBI; corrosion and damage mechanisms; fouling; catalyst life and change-outs; spares; turnaround scope, timing and execution | weekly → multi-year (Reliability) | Reliability, UnitEngineer, CapitalAllocator | DC-WO, DC-DEFER (A1), DC-CAT-TA, DC-CAT-TA-TIME | §21, §32 | M1 sealed damage slots, diagnostic only (IW-01, DR-04) → M4 mechanism cards, RBI/IOW, turnarounds; marked seasons after the four checks (FE-21) |
```

---

### R3-agy_1-15 — Fix five pre-R2 contradictions left unsynced (`DC-REG`, `FORL-REF-811`, `LCFS/CFR` phase, `OPEN-TIE-01`, `fmine-lp` role)

- **Target:** `planning/plan_parts/07_partIV.md` (`§30.1` line 642, `§30.2` lines 686–688, `§30.8` lines 869, 876, 880); `planning/plan_parts/01_part0_partI.md` (`§1.8` line 397); `planning/plan_parts/06_partIII_d.md` (`§26.5` line 739, `§27.0` line 904).
- **Category:** `consistency`
- **Severity:** `high`
- **Rationale:** Five direct contradictions survived Round 2 in Parts I, III-d, and IV:
  1. **`DC-REG` in Gazette:** `08_partV.md:311` explicitly states `(DC-REG is a control-loop class, §44.6, never a filing)`, yet `07_partIV.md:876` (`§30.8` Gazette) still lists `DC-REG` as a Gazette regulatory decision class.
  2. **`FORL-REF-811` as distinct row vs retired alias:** `07_partIV.md:642, 686–688, 869, 880` claims `"This plan keeps 811 as a distinct row ... D12/D13 settle it"`, contradicting `12_partIX.md:861, 903` and `BD-031` (`14_partXI.md:926`), which settled 811 as a never-reissued alias of `510` subcase `rule_edition`.
  3. **`LCFS`/`CFR` phase:** `01_part0_partI.md:397` (`§1.8` Domain 13) still states `"LCFS and CFR with renewables at M3"`, contradicting `R2-cc_1-05` (`07_partIV.md:27, 809–813`: `CFR-CA` M1 fixture-only; `LCFS-CA` and `Cap-and-Invest` M1 when `G-REG-03` requires them, else M2).
  4. **`OPEN-TIE-01` inside `06_partIII_d.md`:** `§27.0` (`06_partIII_d.md:904`) still says `**the pin is OPEN** (§27.9)`, contradicting `§27.11` (`06_partIII_d.md:1127`) in the same file (`OPEN-TIE-01 (**ruled**: pin moves to fmine-recon@a99a6ecc, FD-15)`).
  5. **`fmine-lp` (`PDLP`) role:** `06_partIII_d.md:739` states `"PDLP is therefore a conformance comparator only"`, contradicting `12_partIX.md:521, 631` (`FD-16`, `forl-opt` feature `pdlp`) and `13_partX.md:580, 1066`, where `fmine-lp` is also the FE-17 checked fallback M1 LP backend while `OPEN-OWN-17` is open.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ §30.1 Verdict
-| Hindsight | an edition announced after the decision time is refused (`FORL-REF-811`, a case of 510) | INV-REG-01 |
+| Hindsight | an edition announced after the decision time is refused (`FORL-REF-510`, subcase `rule_edition`; 811 is a retired alias, §60.9) | INV-REG-01 |
@@ §30.2 The edition model
-**Refusal grammar (FE-06 proposal).** R1 defines 811 as a case of 510 (lookahead_violation), and 708 is an alias of
-510. This plan keeps 811 as a distinct row, because its `fix` differs ("use the edition known at t; the later one is
-a restatement"), and records 510 as its parent. D12/D13 settle it.
+**Refusal grammar (§60.9 settlement).** Edition hindsight refuses with `FORL-REF-510` (`lookahead_violation`, exit 3,
+subcase `rule_edition`, with its typed `fix` "use the edition known at t; the later one is a restatement"); 811 is a
+retired alias, never reissued (BD-031).
@@ §30.8 Phase, seats, failure modes, OPEN
-| `RuleEdition`, `RegulatoryProcess`, 811/812, G-REG-01/02/03/04; RFS (30.4)–(30.6) on the lot key; FERC index; CFR and CER apportionment (fixture-only until a Canadian archetype enters); LCFS/CFP/CFS and Cap-and-Invest/CCA if G-REG-03 requires them; sanctions screens on fixtures | M1 |
+| `RuleEdition`, `RegulatoryProcess`, 510(`rule_edition`)/812, G-REG-01/02/03/04; RFS (30.4)–(30.6) on the lot key; FERC index; CFR and CER apportionment (fixture-only until a Canadian archetype enters); LCFS/CFP/CFS and Cap-and-Invest/CCA if G-REG-03 requires them; sanctions screens on fixtures | M1 |
@@ §30.8 Seats and classes
-Seats: Hse (compliance filings, RFS RVO), Controller (RIN subledger), ProductMarketer and CrudeTrader (specs,
-sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2, never delegable;
-HA-RFS-COMPLIANCE; 80.1464), DC-ENV-REPORT, DC-REG.
+Seats: Hse (compliance filings, RFS RVO), Controller (RIN subledger), ProductMarketer and CrudeTrader (specs,
+sanctions), Planner (seasonal editions). Decision classes: DC-RIN-TRADE, DC-RIN-RETIRE (A2, never delegable;
+HA-RFS-COMPLIANCE; 80.1464), DC-ENV-REPORT (`DC-REG` is a regulatory-control-loop class, §44.6, never a filing).
@@ §30.8 Failure modes
-| Hindsight: a plan reads a later edition | 811/510; G-REG-01 probe |
+| Hindsight: a plan reads a later edition | 510 (subcase `rule_edition`; alias 811); G-REG-01 probe |
```

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §1.8 Coverage matrix
-| 13 | Regulatory compliance | RFS obligations and SREs; LCFS and Canada CFR; fuel specifications (Tier 3, CARB, provincial); reporting (EIA, GHGRP, NPRI, TRI); export and sanctions rules | per batch, quarterly, annual compliance | Controller, ProductMarketer, Hse, CrudeTrader | DC-RIN-RETIRE, DC-RIN-TRADE, DC-ENV-REPORT; sanctions screening is a requirement (FORL-REF-813), not a class; HA-RFS-COMPLIANCE | §30, §48–§52 | M1 RFS arithmetic, specs as requirements, bitemporal rulebook → M1; LCFS and CFR with renewables at M3 |
+| 13 | Regulatory compliance | RFS obligations and SREs; LCFS and Canada CFR; fuel specifications (Tier 3, CARB, provincial); reporting (EIA, GHGRP, NPRI, TRI); export and sanctions rules | per batch, quarterly, annual compliance | Controller, ProductMarketer, Hse, CrudeTrader | DC-RIN-RETIRE, DC-RIN-TRADE, DC-ENV-REPORT; sanctions screening is a requirement (FORL-REF-813), not a class; HA-RFS-COMPLIANCE | §30, §48–§52 | M1 RFS arithmetic, specs as requirements, bitemporal rulebook, CFR-CA fixture-only, and LCFS/Cap-and-Invest where G-REG-03 requires them → M1; remaining provincial LCFS/OBPS/TIER at M2; tax credits (45Z/45Q/45V) and RIN lifecycle at M3 (§30.5, §30.8) |
```

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ §26.5 Solver backends
-- **DESIGN (INT-cc3-13; FD-16).** PDLP is therefore a conformance comparator only.
+- **DESIGN (INT-cc3-13; FD-16; FE-17).** PDLP (`fmine-lp`) serves as a dev conformance comparator in `forl-conformance` and as the checked `pdlp` fallback LP backend in `forl-opt` while OPEN-OWN-17 is open (§61.6, §69.4); its outputs always pass the independent checker (§26.6) before any claim is emitted.
@@ §27.0 Verdict table
-| Lift | **DESIGN** From `fmine-recon` with provenance; **the pin is OPEN** (§27.9) | M1 | ADR-022; FD-15 |
+| Lift | **DESIGN** From `fmine-recon@a99a6eccb5` with provenance (**ruled**, OPEN-TIE-01, §27.11) | M1 | ADR-022; FD-15 |
```

---

### R3-agy_1-16 — Unify divergent duplicate Rust definitions for time types (`ClockDecl`/`ClockPeriod`) and solver receipts (`PlanningProblem`/`SolverClaim`/`SolveReceipt`)

- **Target:** `planning/plan_parts/06_partIII_d.md` (`§24.4` lines 121–123, `§25.1` lines 391–396, `§26.3` lines 667–675); `planning/plan_parts/12_partIX.md` (`§57.4` lines 143–144, `§61.4` lines 975–981).
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:** Two core substrate/kernel APIs have conflicting Rust definitions in Part III-d and Part IX:
  1. **Time types:** `06_partIII_d.md:394–395` defines `ClockDecl { name, period, phase, role: ClockRole }` and `ClockPeriod { Fixed(SimDurationNs), Civil(PeriodRule) }`; `12_partIX.md:143–144` defines `ClockDecl { name, period, phase }` (omitting `role`) and `ClockPeriod { FixedNs(NonZeroI64), Civil(CalendarRuleId) }` — and `06_partIII_d.md:121–123` also re-declares `QuadTemporalStamp` and `TimeAxis`. Give `12_partIX.md` `§57.4` (`forl-types`) the single canonical definitions (keeping `ClockPeriod::FixedNs(NonZeroI64)` so zero/negative periods cannot construct, and carrying `role: ClockRole` in `forl-clock`'s registry entry or on `ClockDecl`).
  2. **Solver claim/receipt:** `06_partIII_d.md:668–674` defines `SolverClaim`/`SolveReceipt` using `lower: Money`, `FarkasRay`, `Direction`, `Digest32`, `BackendPin`, `WorkUsed`, while `12_partIX.md:975–981` defines the same three structs using `lower: Bound`, `ProofId`, `WitnessId`, `ContentId`, `BuildId`, `KernelWork` (`ContentId`/`BuildId`/`KernelWork` are not `forl-types` names!). Give `06_partIII_d.md` `§26.3` (`forl-plan`) the single canonical home (using `Digest32` and `WorkMeter`/`WorkUsed` from `forl-types`) and keep only `RowCheck` in `12_partIX.md` `§61.4`.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ §24.4 Observation and lab delay
-pub struct ChannelValue { pub state: KnowledgeState, pub stamp: QuadTemporalStamp }          // INT-cc2-5
-pub struct QuadTemporalStamp { pub axis: TimeAxis, pub valid: (SimTimeNs, SimTimeNs), pub collected: Option<SimTimeNs>,
-                               pub available: SimTimeNs, pub recorded: SimTimeNs, pub vintage: Option<VintageId> }
-pub enum TimeAxis { Sim(WorldId), Utc }  // never mixed (C030)
+pub struct ChannelValue { pub state: KnowledgeState, pub stamp: QuadTemporalStamp }          // INT-cc2-5
+// `TimeAxis` and `QuadTemporalStamp` have their single canonical home in `forl-types` (§57.4).
@@ §25.1 Time: SimTimeNs and the time triad
-// forl-types (S0) and forl-clock (E, M0). `Tick` is a retired alias of SimTimeNs (ADR-024; R1 §2 mapping).
-pub struct SimTimeNs(pub i64);            // ns since the world epoch; "step" means one kernel advance
-pub struct SimDurationNs(pub i64);
-pub struct ClockDecl { pub name: ClockName, pub period: ClockPeriod, pub phase: SimDurationNs, pub role: ClockRole }
-pub enum ClockPeriod { Fixed(SimDurationNs), Civil(PeriodRule) }   // Civil: registries/calendars.toml, never floats
+// `SimTimeNs`, `SimDurationNs`, `ClockDecl` and `ClockPeriod` (`FixedNs(NonZeroI64) | Civil(CalendarRuleId)`) have
+// their single canonical home in `forl-types` (§57.4); `forl-clock` binds each `ClockDecl` to its `ClockRole`.
 pub struct TimeTriad { pub sim: SimTimeNs, pub civil: (CivilDate, PeriodCode), pub stamp: QuadTemporalStamp } // INT-cc2-4
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §61.4 The independent checker
-```rust
-pub struct PlanningProblem { data: SparseProblemRef, canonical_rows: Vec<ConstraintId>, units: ScaleMap,
-                             assumptions: InputArtifactRef, domain: ModelDomain }                     // B3 §5.1
-pub enum SolverClaim { Bound { feasible: PlanRef, lower: Bound, upper: Bound },
-                       Feasible { plan: PlanRef, unresolved_gap: bool },
-                       ProvenInfeasible { ray: ProofId }, ProvenUnbounded { feasible: WitnessId, ray: ProofId } }
-pub struct SolveReceipt { problem: ContentId, backend: BuildId, settings: ContentId, claim: SolverClaim,
-                          independent_check: ProofId, work: KernelWork }
-pub enum RowCheck { EqualityC1 { atol: f64, rtol: f64 },          // per-row class (DR-X2-8)
-                    HardInequality { margin: Quantity<Dim, Basis> },  // capacity or safety at the admissible margin
-                    SoftInequality { atol: f64 } }
-```
+```rust
+// `PlanningProblem`, `SolverClaim` and `SolveReceipt` have their single canonical home in `forl-plan` (§26.3).
+// `forl-opt` adds the per-row checker policy:
+pub enum RowCheck { EqualityC1 { atol: f64, rtol: f64 },          // per-row class (DR-X2-8)
+                    HardInequality { margin: Quantity<Dim, Basis> },  // capacity or safety at the admissible margin
+                    SoftInequality { atol: f64 } }
+```
```

---

### R3-agy_1-17 — Unify divergent duplicate Rust definitions for `ExploitReport`, `InformationOption`/`InfoOption`, `SealedTruth`, and `CompiledArchetype`

- **Target:** `planning/plan_parts/08_partV.md` (`§36.4` lines 696–701, `§40.2` line 1572); `planning/plan_parts/02_partII.md` (`§11.7` lines 936–943); `planning/plan_parts/09_partVI.md` (`§43.3` line 690); `planning/plan_parts/06_partIII_d.md` (`§24.8` lines 235–241).
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:** Four additional Rust structs are declared twice with conflicting field names or types across parts:
  1. **`ExploitReport`:** `08_partV.md:696–701` uses `RedTeamKind`, `Money`, `exploit_margin` and omits `requirement_bypass` and `reproduced`; `13_partX.md:336–343` (`forl-vv`, canonical home) uses `HunterKind`, `MoneyCents`, `margin_at_estimand`, `requirement_bypass: Option<RequirementId>`, and `reproduced: Option<ReproductionRef>` (required before INC0).
  2. **`InformationOption` vs `InfoOption`:** `02_partII.md:936–943` defines `forl-gym-contract::InformationOption { action, cost, delay, expiry_risk, evsi, status, flips_if }`, while `09_partVI.md:690` references `forl-gym-contract::InfoOption { what, cost, lead_time, evsi, mc_se, feasible_by_deadline }`. Unify on `InformationOption` in `§11.7` (adding `feasible_by_deadline: bool` and `mc_se: Option<Money>`) and point `§43.3` to it.
  3. **`SealedTruth<T>`:** `06_partIII_d.md:50` (`forl-truth`) defines `SealedTruth<T> { payload: T, commitment: Digest32 }`, while `08_partV.md:1572` defines `SealedTruth<T> { inner: T }` (dropping `commitment`). Keep `§24.2` as single home.
  4. **`CompiledArchetype`:** `06_partIII_d.md:237–240` defines a 7-field subset while `10_partVII_appI.md:1233–1249` defines the full 15-field `forl-archetype::CompiledArchetype` (with `archetype_id`, `tags`, `unit_set`, `slate_prior`, `calibration`, `gate_eligible_for_site_claim`, `no_authority`, `rights`). Keep `§51.3` as single home.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §36.4 The foils
-```rust
-pub struct ExploitReport {              // B7, with R1 names
-    battery: BatteryId, hunter: RedTeamKind /* DeterministicOptimizer | BoundaryProber | LlmCampaign */,
-    raw_gain_vs_bl_lp: Money, true_runout_delta_vs_bl_lp: Money,   // exact C0 cents
-    exploit_margin: Money,             // raw − true; > MDE ⇒ 606 at INC0
-    violated: Vec<GateId>, minimized_transcript: Digest32 /* becomes FOIL-k */ }
-```
+`ExploitReport` (including `HunterKind`, `margin_at_estimand`, `requirement_bypass`, and `reproduced: Option<ReproductionRef>` required before INC0) has its single canonical definition in `forl-vv` (§64.9).
@@ §40.2 Seal custody
-// forl-truth: type privacy only (mining's pattern; compile-fail doctests). No key derivation here.
-pub struct SealedTruth<T> { inner: T }               // no public accessor; readable only by WorldRunner (314)
+// `SealedTruth<T> { payload: T, commitment: Digest32 }` has its single canonical definition in `forl-truth` (§24.2):
+// private fields, compile-fail doctests, no Debug/Serialize/getter; readable only by `WorldRunner` (314).
```

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §11.7 The value of information
 pub struct InformationOption {           // type in forl-gym-contract; rendered by forl-surface; ask next_best_info
     pub action: InfoPurchase,            // Assay | LabSample | CompatibilityTest | Inspection | TestRun | Intel
-    pub cost: Money, pub delay: SimDurationNs,
+    pub cost: Money, pub delay: SimDurationNs, pub feasible_by_deadline: bool,
     pub expiry_risk: Option<Claim<Probability>>, // the decision option lapses before the result arrives
-    pub evsi: Claim<Money>,              // EVSI net of cost and delay, with its own evidence class
+    pub evsi: Claim<Money>, pub mc_se: Option<Money>, // EVSI net of cost and delay, with its own evidence class
     pub status: VoiStatus,               // Positive | Negative | Indeterminate{se}
     pub flips_if: Vec<FlipCondition>,
 }
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §43.3 DecisionCard
-    pub info_options: Vec<InfoOption>,       // { what, cost, lead_time, evsi, mc_se, feasible_by_deadline } (G-HELM-6)
+    pub info_options: Vec<InformationOption>, // single home §11.7 (forl-gym-contract; carries feasible_by_deadline, G-HELM-6)
```

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ §24.8 Compiled archetypes as sealed worlds
-```rust
-// forl-archetype (E, M1). The compiler and its public inputs are in §51; this is the world side.
-pub struct CompiledArchetype { pub site_uid: Option<SiteUid>, pub lane: EvidenceLane, pub archetype_class: ArchetypeClass,
-    pub config_vintage: VintageId, pub assay_basis: AssayPackRef /* Tier-A only */,
-    pub declared_assumptions: Vec<DeclaredPrior>, pub structural_uncertainty_box: ParameterBox /* ModelConditional */ }
-pub enum ArchetypeClass { FuelsCoker, FuelsCrack, Hydroskim, SpecialtyLube, Asphalt, RDConvert }
-```
+`CompiledArchetype` (15 fields, including `archetype_id`, `tags`, `unit_set`, `slate_prior`, `calibration`,
+`gate_eligible_for_site_claim = false`, `no_authority` and `rights`) and `ArchetypeClass` have their single canonical
+home in `forl-archetype` (§51.3); the world builder consumes them here.
```

---

### R3-agy_1-18 — Fix Appendix I missing `FL` consumer tags for R2 forecast families (`F7r`, `F10`, `F11`), `SRC:ASY-15` classification conflict, and wrong `App. E/K` reference

- **Target:** `planning/plan_parts/10_partVII_appI.md` (`§51.2` line 1226, `§52.4` lines 1606–1607, Appendix I lines 1809, 1822, 1979).
- **Category:** `correctness`
- **Severity:** `high`
- **Rationale:** Three concrete Part VII / Appendix I defects from Round 2:
  1. **Missing `FL` consumer tags:** Round 2 added forecast families `F7r` (`SRC:EIA-17`), `F10` (`SRC:EIA-04`), and `F11` (`SRC:CA-02`), yet none of those three Appendix I rows carries `FL` in its `FORL` consumer column (`EIA-04` has `AC HC PP`, `EIA-17` has `CT HC`, `CA-02` has `AC HC PP`). Just as `G-DATA-RIGHTS-01(h)` checks `PP` tags, Appendix I's `FL` column now contradicts `§52.4`.
  2. **`SRC:ASY-15` classification contradiction:** `10_partVII_appI.md:1226` (`§51.2` table) labels `SRC:ASY-15` as `"ASY-15 internal"` / `"internal fit (B)"`, contradicting Appendix I (`10_partVII_appI.md:2043`), `§48.18`, and `§49.3`, which classify `SRC:ASY-15` (Crudemonitor / COA) as `B-at/RA {at}` (publishable with attribution, `AS(A) CVC`), **not** internal.
  3. **Wrong appendix letter:** `10_partVII_appI.md:1606–1607` (`LQ-R2G-3`) cites `"with DR-08 in App. E/K"`, whereas `DR-08` lives in **Appendix C** (`15_appendices.md:296`), not Appendix E (constraints) or Appendix K (prior art).
- **Proposed Change:**

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ §51.2 Archetype inputs
-| Layer-A assays and named-synthetic crudes | `ASY-12`, `-13`, `-14`, `-09`; `ASY-15` internal | static | PublicObserved (A); internal fit (B) | `assay_basis` |
+| Layer-A assays and named-synthetic crudes | `ASY-12`, `-13`, `-14`, `-09` (Tier A); `ASY-15` (`B-at/RA {at}`, publishable with attribution, §49.3) | static | PublicObserved | `assay_basis` |
@@ §52.4 LQ-R2G-3
-names no third-party source → Tier A"; its record lives with OPEN-OWN-04 in Part X §69 and with DR-08 in
-App. E/K.
+names no third-party source → Tier A"; its record lives with OPEN-OWN-04 in Part X §69 and with DR-08 in
+App. C.
@@ Appendix I.1 US federal: EIA (DOE)
-| `SRC:EIA-04` | Petroleum Supply Monthly (PSM): refinery net input, net… | EIA | aggregate | monthly (last business day) · ~2 months (Aug-2026 data… | 1981 for most… | active | P0 | PAGE | A/RA {at,k} | AC HC PP |
+| `SRC:EIA-04` | Petroleum Supply Monthly (PSM): refinery net input, net… | EIA | aggregate | monthly (last business day) · ~2 months (Aug-2026 data… | 1981 for most… | active | P0 | PAGE | A/RA {at,k} | AC HC FL PP |
@@ Appendix I.1 US federal: EIA (DOE)
-| `SRC:EIA-17` | Weekly retail gasoline and on-highway diesel prices (Gasoline… (EIA-878; EIA-888) | EIA | aggregate by grade/formulation/sulfur | weekly (Monday price) · 1 day (2026-11-23 prices… | 1990-08-20 | active | P1 | API | A/RA {at,k} | CT HC |
+| `SRC:EIA-17` | Weekly retail gasoline and on-highway diesel prices (Gasoline… (EIA-878; EIA-888) | EIA | aggregate by grade/formulation/sulfur | weekly (Monday price) · 1 day (2026-11-23 prices… | 1990-08-20 | active | P1 | API | A/RA {at,k} | CT HC FL |
@@ Appendix I.5 Canada
-| `SRC:CA-02` | Supply and disposition of crude oil and equivalent (monthly) (Table 25-10-0063-01) | Statistics Canada | 35 lines: production by type (light/medium… | monthly · ~2 months (Aug-2026… | 2016-01 | active | P0 | API | A/RA {at} | AC HC PP |
+| `SRC:CA-02` | Supply and disposition of crude oil and equivalent (monthly) (Table 25-10-0063-01) | Statistics Canada | 35 lines: production by type (light/medium… | monthly · ~2 months (Aug-2026… | 2016-01 | active | P0 | API | A/RA {at} | AC HC FL PP |
```

---

## Medium-Severity Proposals

### R3-agy_1-19 — Dedupe Appendix G.1 (`UA-FORL-20..30`) and G.2 (`FD-01..22`) against `§56.1` and `§59.3`

- **Target:** `planning/plan_parts/15_appendices.md` (Appendix G.1 lines 861–875, Appendix G.2 lines 877–902).
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:** Appendix G duplicates two full authoritative tables verbatim and already exhibits drift: G.1 repeats all 11 rows of `UA-FORL-20..30` from `11_partVIII.md` `§56.1`, and G.2 repeats all 22 rows of `FD-01..22` from `12_partIX.md` `§59.3` with truncated git pins (`f2545c6b0` vs `f2545c6b0f`, `9433883bb` vs `9433883bb3`, `16d42659c` vs `16d42659c9`) and omitted `UA` mappings. Both subsections already acknowledge `"if they differ, §56.1 governs"` / `"if they differ, §59.3 governs"`. Replace the duplicated rows with concise cross-references to their single homes (`§56.1` and `§59.3`), keeping `UA-FORL-01..19`, `UA-FCHEM-*`, and the ownership invariants in Appendix G with zero depth loss.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/15_appendices.md
+++ b/planning/plan_parts/15_appendices.md
@@ Appendix G.1 Upstream asks
-| UA-FORL-20 | Runtime adapter `peng-robinson-pure` → `PengRobinsonComponentV1` [fs-thermochem or fs-matdb] | §56.1; UA-OR-3 | M1 PR cards | FORL adapter in the bridge (§55.1) |
-| UA-FORL-21 | Constitutive-parameter uncertainty/covariance [fs-matdb, xtask]; co-file UA-FCHEM-11 | §56.1; UA-OR-5 | M1 parameter uncertainty | `ForlParamUncertainty` in the catalogue, else 203 |
-| UA-FORL-22 | `matdb-catalog --root <dir>` [xtask] | §56.1; UA-OR-6 | M1 catalogue index | FORL catalogue index |
-| UA-FORL-23 | fs-qty aliases bar, psi, °F, °R, bbl, BTU, tonne, day [fs-qty] | §56.1; UA-OR-7 | optional | `forl-qty` boundary conversion |
-| UA-FORL-24 | Electrolyte activity algebra (eNRTL or Kent–Eisenberg) [fs-thermochem] | §56.1; UA-OR-8 | M4 sour-water physics | L1 shortcut cards, uncertified |
-| UA-FORL-25 | Path-independent `matdb-pack` output or a documented guarantee [xtask] | §56.1 | M1, only if PK-2 fails | relative paths only |
-| UA-FORL-26 | Refresh `COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:387` [FS docs] | §56.1 | none | cite code and CONTRACT only |
-| UA-FORL-27 | PR78 κ and Twu / Mathias–Copeman α as named laws [fs-thermochem] | §56.1; UA-OR-1 | M2 | ω-remap, uncertified (OPEN-FLG-03) |
-| UA-FORL-28 | RECONV pinned worker closure and qualification receipt | §56–§56.1 | M4 | W-4 gated; M2 oracle-only slice |
-| UA-FORL-29 | Domain-general FS seed-v1 card contribution | §54.8 PK-10, §56.1 | M2 | FORL-tree packs under OPEN-OWN-02/04 |
-| UA-FORL-30 | Pair-parameter manifest profile and provenance | §55.1, §56.1 | M1 | FORL-local PrPairParams |
-
-**§56.1 is the single home of UA-FORL-20..30, and §59.5 routes them.** These rows are an index; if they differ, §56.1
-governs.
+| UA-FORL-20..30 | FrankenSim thermo/matdb/qty/RECONV/seed-v1/pair-parameter asks (11 rows, routed via §59.5) | §56.1 (single home) | M1–M4 per §56.1 | per-row fail-closed defaults in §56.1 |
 | Co-filed | UA-FCHEM-05 species-v2, -06 kinetics-v2, -07 fractional orders, -11 parameter uncertainty, -17 CRPS/Brier, -19 fastmcp on AS 0.7, -24 determinism and replay | RR4 §8 | — | As FrankenChemistry's defaults |
@@ Appendix G.2 Foundation dependency ledger (FD)
-| FD | Upstream@pin → FORL consumer | Mode; gate |
-|---|---|---|
-| FD-01 | asupersync =0.7.0 → `forl-runtime` | pin, one package id in CI; G-SUB-RESOLVE (M0) |
-| FD-02 | fsqlite@9433883bb → `forl-store` | pin; rebuildable one-writer cache |
-| FD-03, -04 | fs-qty (`nightly-2026-08-31`), fs-evidence @FS → `forl-qty`, `forl-claim` | pin; `forl-qty` sole importer, yet 57 FS crates compile `fs-qty` transitively (FE-30) |
-| FD-05 | fs-matdb and `xtask matdb-pack` @FS → `forl-matdb` | pin, offline; G-SUB-PACK (M0–M1, fixtures; FE-07) |
-| FD-06 | fs-thermochem at the 40-hex FS revision in the admitted stack lock → `forl-thermo-bridge` | pin; G-SUB-THERMO (M1–M2); `one-host` ceiling ; no default features; T-2, T-3 and T-9 at the candidate pin before promotion |
-| FD-07 | fsci-integrate, -opt, -sparse @f2545c6b0 → flowsheet, opt, recon, calib-market | pin; G-SUB-OPT |
-| FD-08, -09 | fnx@16d42659c → flowsheet, crosswalk; clarabel 0.11.1 (exact, QDLDL pinned explicitly, `default-features` pinned) → `forl-opt` | fnx: pin. Clarabel: **blocked**, no production `Cargo.toml` links it until OPEN-OWN-17 is ruled; scratch/dev only (FE-17) |
-| FD-10, -11 | fastmcp@83e91863 (AS 0.6.2) → `forl-mcp`; ftui@50f14149 → `forl-tui` | version island; pin |
-| FD-12 | frankensearch@b2793dd2 → `forl-search-worker` | worker |
-| FD-13 | FA@47a8b993e9 → `forl-fa-bridge` | out of process; G-SUB-FA non-blocking prequal, re-run at current rev (OPEN-R1-14) |
-| FD-14 | FrankenSim → `forl-fsim-worker` | worker; G-SUB-REPLAY |
-| FD-15, -16 | fmine-recon@a99a6eccb5 → `forl-recon` (supersedes ADR-011's `7ccdef62`, which lacks `bias`, `identifiability` and `certificate`); fmine-lp (by rev) → `forl-conformance` (dev) and the `forl-opt` `pdlp` fallback | lift with provenance-diff test (G-TIE-LIFT); dev comparator; checked fallback backend |
-| FD-17 | fs-casebook, -detaudit, -mms, -vvreg, -voi @FS → `forl-vv` | dev; G-VV-RG5 |
-| FD-18..20 | fs-blake3 → `forl-types`; fs-math → `forl-qty`; fs-ivl → `forl-opt` (@FS, direct) | pin; G-SUB-RESOLVE (FE-08); FD-18 also official BLAKE3 vectors; FD-19 G-NUM-01 |
-| FD-21 | one signature crate (algorithm by ADR) → `forl-signer`, `forl-verify`, `forl-warrantd` | non-suite; non-durable dev keys until OPEN-OWN-19 |
-| FD-22 | `fs-eproc` @ admitted FS rev → `forl-calib` | pinned runtime for §10.5 pairwise e-process and §38.6 e-BH; `forl-vv` uses the wrapper |
-
-**§59.3 is the single home of the FD ledger.** This table is an index only; if they differ, §59.3 governs.
+**§59.3 is the single canonical home of `FD-01`–`FD-22`** (pins, FORL consumers, isolation modes, admission gates and
+fallbacks; `§59.4` holds the posture of every other suite/FrankenSim crate). Appendix G does not duplicate the rows so
+git revisions and consumer lists cannot drift.
```

---

### R3-agy_1-20 — Dedupe Determinism Classes (`C0`–`C4`) and Three-Verifier Split between Part IX (`§61.5`, `§63.4`) and Part X (`§64.8`)

- **Target:** `planning/plan_parts/13_partX.md` (`§64.8` lines 284–316).
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:** `13_partX.md` `§64.8` restates the complete 5-row determinism-class table from `12_partIX.md` `§61.5` (`:1030–1035`) and the complete 3-row verifier/trust-root table from `12_partIX.md` `§63.4` (`:1310–1325`), explicitly noting `"where the wording differs, §61.5 governs"` (`:298`) and `"§63.4 (single home)"` (`:311`). Replace both duplicated tables in `§64.8` with a compact gate-binding summary that references `§61.5` and `§63.4` while preserving every V&V gate mapping and `forl-verify` completeness requirement.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §64.8 Determinism, receipts, forl-verify and three trust roots
-| Class | Contract | FORL surfaces | Gate |
-|---|---|---|---|
-| C0 | Exact integer, rational or verified-enclosure arithmetic with canonical bytes; bit-identical across aarch64/x86-64, debug/release and worker counts | money; `StreamState` element ledgers; DES event order; seed keys; `BatteryId`; requirement verdicts; rational LP basis checks | G-VV-RG5-02, `forl-verify` |
-| C1 | Bit-identical on one ISA and toolchain across runs, 1/2/4/8 workers and batchings | L1/L2 trajectories; cached BL casts; paired `ScoreRow`s. A thermo-dependent output is C1 only as `one-host` plus worker invariance until a multi-host audit exists (INT-cc3-5) | G-VV-RG5-01/02 |
-| C2 | Bit-identical only at a fixed worker count, schedule, ISA and binary | fixed-partition diagnostics; refused for confirmation leaderboards (605) | G-VV-RG5-01 |
-| C3 | Statistical reproducibility with declared seeds, power and coverage | cross-ISA C1 comparisons in bands; importance-sampled rare events; hindcasts | G-VV-RG5-01, RGV |
-| C4 | Uncontrolled | LLM sampling. Re-scoring a frozen `AgentTranscript` through the gym is C1, and C0 for money, mass and verdicts | transcript hash |
-
-**Receipts (single home §62.6; R1 ADR-001).** The receipt schema `forl.receipt.v1` is defined once, in §62.6. The
-fields V&V depends on are `gate_eligible: EligibilityScope` (G-VV-RGR-03), `determinism: DeterminismClaim` with its
-class, `HostScope` (`OneHost | SameIsa | CrossIsa`, §61.5) and worker invariance kept apart (FE-08), `scope`
-(G-VV-RG5-03), and `catalogue` and `calendars` (replay, §62.7). The class contracts in the table above restate §61.5
-for the gate mapping; where the wording differs, §61.5 governs.
+**Determinism classes and receipts (single homes §61.5 and §62.6; R1 ADR-001).** `§61.5` defines `C0ExactCrossIsa`–`C4Uncontrolled`,
+`HostScope`, `WorkerInvariance` and the weakest-link rule (including `fs-thermochem`'s `OneHost` ceiling); `§62.6`
+defines `forl.receipt.v1`. V&V binds each class to its gates: `C0` → `G-VV-RG5-02` and `forl-verify`; `C1` →
+`G-VV-RG5-01`/`02`; `C2` → `G-VV-RG5-01` (refused on confirmation leaderboards, 605); `C3` → `G-VV-RG5-01` and `RGV`;
+`C4` → frozen transcript hash (re-scoring a frozen transcript is `C1`, and `C0` for money, mass and verdicts). The
+receipt fields V&V enforces are `gate_eligible: EligibilityScope` (G-VV-RGR-03), `determinism: DeterminismClaim`
+(FE-08), `scope` (G-VV-RG5-03), and `catalogue`/`calendars` (replay, §62.7).
@@ §64.8 Three verifiers
-| Verifier | Trust root | Verifies | Never verifies |
-|---|---|---|---|
-| `forl-verify` | §63.4 (single home): the trusted scope manifest, the pinned `forl.receipt.v1` schema and the published log-checkpoint keys | receipts, claim rows, episode logs, C0 closure | authority, financial statements |
-| Warrant signer verifier | human root public keys (OPEN-OWN-19) | `HumanAuthorityToken`, `Ratification`, grant chains | physics, money |
-| `fa-verify` | FA checkpoint keys | `.fab` financial bundles | gym scores |
-
-The three share frozen malformed and honest test vectors and are never merged (INT-cc3-19; DR-17).
+**Three verifiers (single home §63.4; DR-17; INT-cc3-19).** `forl-verify`, the Warrant signer verifier and `fa-verify`
+hold disjoint trust roots and scopes as specified in `§63.4`, are never merged, and share frozen malformed and honest
+test vectors gated by `G-SEC-01` and `G-VV-RG5-03`.
```

---

### R3-agy_1-21 — Dedupe Independent Checker Algorithm (`§26.6` vs `§61.4`) and Seal Custody (`§40.2` vs `§63.6`)

- **Target:** `planning/plan_parts/12_partIX.md` (`§61.4` lines 987–1012, `§63.6` lines 1351–1367).
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:** Two detailed algorithms are written out in full in two different parts:
  1. `06_partIII_d.md` `§26.6` (`:751–782`) states the **more general** independent-checker algorithm (mixed-sign equality balances `Ax = b`, `Gx ≤ h`, two-sided bounds `l ≤ x ≤ u`, exact Farkas and unboundedness rays, and the R1-agy_1-08 struck-repair note), while `12_partIX.md` `§61.4` (`:987–1012`) restates the narrower `l = 0` special case plus the identical `max 4x + 3y` worked example. Keep `§26.6` as the single home for the general checker math and keep `§61.4` focused on `RowCheck`, `GB-NUM-1`, and the `G-SUB-OPT` 100-case matrix.
  2. `08_partV.md` `§40.2` (`:1568–1589`) is the declared single home of `block_key`/`ArenaSecret` and mining's `SealKey::mint` critique, yet `12_partIX.md` `§63.6` (`:1351–1362`) repeats the same `SealKey::mint` lines and `block_key` formula verbatim. Trim `§63.6` to point to `§40.2` while preserving `§63.6`'s unique `INV-OWN-03`, twin-history (`FE-02`), `GATE-SP-05` leak response, and `OPEN-OWN-12` default.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §61.4 The independent checker
-**Algorithm (DESIGN).** The problem is `max cᵀx` subject to `Ax ≤ b`, `0 ≤ x ≤ u`. Equality, free-variable and
-other bound forms are transformed explicitly, and each keeps its map to the source constraints. §26.6 states the same
-bound in general form (Ax = b with free y, Gx ≤ h with z ≥ 0, l ≤ x ≤ u): U = bᵀy + hᵀz + Σⱼ[uⱼ·max(0, rⱼ) +
-lⱼ·min(0, rⱼ)]; the two coincide for l = 0 with equalities split.
-
-1. **Primal.** Recompute `Ax` in original units with fixed-order dot products over sorted `ConstraintId`s (C1).
-   - Equality rows pass when `|aᵢx − bᵢ| ≤ atolᵢ + rtolᵢ·|bᵢ|`. In X2's probe only 26 of 10,000 float points
-     satisfied a decimal yield row exactly, so C0 equality for f64 plans would refuse honest plans (DR-X2-8).
-   - Hard rows are checked against the declared admissible margin. A default float residual is never permission.
-2. **Dual bound, robust to an imperfect dual.** For any `y ≥ 0`, write `r = c − Aᵀy`. Since
-   `yᵀAx ≤ yᵀb` and `rⱼxⱼ ≤ max(0, rⱼ)·uⱼ`, it follows that `cᵀx ≤ bᵀy + Σⱼ max(0, rⱼ)·uⱼ` for every feasible x.
-   - Evaluated with `fs-ivl` outward rounding, this gives a C0 upper bound even when the IPM or PDLP dual is only
-     approximately feasible.
-   - It needs finite `uⱼ`. An unbounded column without dual feasibility gives no `Bound` claim.
-3. **Gap.** `upper − cᵀx` as an interval. `Bound` is claimed only when the gap is ≤ the declared tolerance (TARGET
-   0.05%, or $0.01/bbl equivalent, whichever is tighter on designated fixtures).
-4. **Infeasibility** is certified by a Farkas vector `y ≥ 0` with `Aᵀy ≥ 0` and `bᵀy < 0`. **Unboundedness** is
-   certified by a feasible base point plus a direction `d ≥ 0` with `Ad ≤ 0` and `cᵀd > 0`. Both are checked in
-   exact rationals or outward intervals.
-5. **Money.** Recompute the plan's money in C0 rationals with §57 rounding. Never take the solver's objective.
-
-**Worked example (FACT, B3 §7.2 probe).**
-- Problem: max 4x + 3y subject to x + y ≤ 10 and 2x + y ≤ 14.
-- The vertex (4, 6) gives 34. The dual (2, 1) gives `Aᵀy = (4, 3) ≥ c` and `bᵀy = 34`, so the gap is 0.
-- The variants (5,5; 2,1), (4,6; 2,0) and (0,10; 2,1) refuse for primal, dual and gap respectively.
-- This verifies the checker's logic on a toy. It measures no backend.
+**Algorithm (DESIGN; single home §26.6).** `§26.6` specifies the general-form checker (`Ax = b`, `Gx ≤ h`,
+`l ≤ x ≤ u`: primal `RowCheck` in original units with sorted `ConstraintId` dot products, C0 `fs-ivl` outward-rounded
+dual bound `U` with no dual-repair loop, exact Farkas/unboundedness witnesses, C0 rational money recomputation, and the
+B3 §7.2 `max 4x + 3y` toy verification including primal/dual/gap refusal variants `(5,5; 2,1)`, `(4,6; 2,0)`,
+`(0,10; 2,1)`). `forl-opt` claims `Bound` only when the certified interval gap `upper − cᵀx` is ≤ the declared
+tolerance (TARGET 0.05%, or $0.01/bbl equivalent, whichever is tighter on designated fixtures).
@@ §63.6 Seal custody
-- **FACT (B2 §6).** Mining's `SealKey::mint` is blake3(`"FMINE-SEAL-V1:"` ‖ seed_root ‖ tag)
-  (`fmine-gen/src/seal.rs:55-63`), so anyone holding the seed root can recompute the key. The type privacy and
-  compile-fail tests (`seal.rs:9-20, 79-131`) are sound and are reused. A redacting `Debug` on `SealedTruth`
-  (RR4 §6) is also reused.
-- **DESIGN.**
-  - The seal key is `block_key(ArenaSecret, DesignId, SeedBlockId, tag)`, keyed BLAKE3 over
-    `"FORL-ARENA-SEAL-V1" ‖ DesignId ‖ SeedBlockId ‖ tag` (single home §40.2). `BatteryId` hashes the seed-block
-    commitments computed from these keys. `ArenaSecret` lives only in `ScenarioVaultRegion` of
-    `forl-arena` (§58.4).
-  - No API returns a `seed_root`; there is no getter.
-  - Confirmation seed roots are fresh, disjoint, server-held blocks minted per battery (FE-05). `DesignId` hashes
-    the manifest **without** seed commitments, and the commitments go into `BatteryId`.
+- **DESIGN (single home for `block_key`, `ArenaSecret` and mining's `SealKey::mint` audit: §40.2).** `forl-truth`
+  reuses mining's type privacy and compile-fail tests (`fmine-gen/src/seal.rs:9-20, 79-131`) plus a redacting `Debug`
+  (RR4 §6) while replacing key derivation with §40.2's server-secret `block_key` inside `forl-arena`'s
+  `ScenarioVaultRegion` (§58.4). No API returns a `seed_root`; `DesignId` hashes the manifest without seed commitments,
+  and fresh disjoint confirmation block commitments enter `BatteryId` (FE-05).
```

---

### R3-agy_1-22 — Dedupe `OPEN-OWN-01` options table (`§46.4` vs `§69.3`) and remove stale 8-variant `SlotPhase` note in `§31.10`

- **Target:** `planning/plan_parts/13_partX.md` (`§69.3` lines 1045–1053); `planning/plan_parts/07_partIV.md` (`§31.10` lines 1075–1082).
- **Category:** `dedupe`
- **Severity:** `medium`
- **Rationale:**
  1. `09_partVI.md` `§46.4` (`:1364–1378`) and `13_partX.md` `§69.3` (`:1045–1053`) share the exact heading `"What each OPEN-OWN-01 option changes"` and duplicate options `(a)`–`(d)` with subtle drift (`§46.4` lists `G-WAR-01..04; G-WAR-05 in shadow` and `BET-14a in shadow only` under `(a)`, whereas `§69.3` lists `G-WAR-03 (gym); G-WAR-05 conditional` and `—` for bets). Keep `§46.4` as the single detailed matrix and reduce `§69.3` to a compact pointer plus the cross-option `"Never, under any option"` invariant.
  2. `07_partIV.md:1076–1077` duplicates `pub enum SlotPhase` from its single home `12_partIX.md:1200` AND carries a stale comment `"§62.6 lists 8 variants and must carry these 10"` — `12_partIX.md:1200` already carries all 10 variants!
- **Proposed Change:**

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §69.3 What each OPEN-OWN-01 option changes
-| Option | `forl-warrantd` | Dispatch | Gates that become binding | Bets tested | Never, under any option |
-|---|---|---|---|---|---|
-| (a) default | dormant crate at M2 | `null` | G-WAR-03 (gym); G-WAR-05 conditional, slipping nothing | — | ISA-L0..L2 or SIS writes; plant-operations autonomy milestone; delegation of a never-delegable act (`human_acts.toml`) |
-| (b) | active for DC-FCST and DC-DQ in FORL's ledger | `null` | G-WAR-04, G-WAR-05 | BET-14a | same |
-| (c) | active; pilot write lane | `etrm-file`, `nomination-file`, `lims-req`, `cmms-req` at M5, by ruling (needs OPEN-OWN-11 repair (b) and OPEN-OWN-13) | + G-M5-AUTH, G-WAR-06 | BET-14a, BET-14b | same; A3 only with a veto window closing before binding |
-| (d) | never created | `null` | G-WAR-03 only | — | same; P exports stay advisory files carried by a human |
+The full option-by-option matrix (`(a)` default through `(d)`: `forl-warrantd` state, adapters, classes above A2,
+binding gates, bets tested, and counsel/owner prerequisites) has its single canonical home in Part VI `§46.4`
+(with phased rollout in `§46.5`). **Invariant across all four options:** FORL never writes to ISA-L0..L2 or SIS,
+never schedules a plant-operations autonomy milestone, never delegates any never-delegable act in `human_acts.toml`,
+and under `(c)` permits A3 commercial classes only with a proven veto-before-binding window (`OPEN-OWN-11` repair (b)
+and `OPEN-OWN-13`).
```

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ §31.10 FA bridge
-pub enum SlotPhase { Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan,
-    Indeterminate, Drift }   // the full outbox state machine; §62.6 lists 8 variants and must carry these 10
+// `SlotPhase` (10 variants: Planned, Prepared, Imported, Reviewed, PlannedAtFa, Committed, Refused, Replan,
+// Indeterminate, Drift) has its single canonical home in `forl-fa-bridge` (§62.6).
```

---

### R3-agy_1-23 — Complete the `registries/` inventory in Part IX `§60.7` and assign creator beads in `BD-032`

- **Target:** `planning/plan_parts/12_partIX.md` (`§60.7` lines 731–733); `planning/plan_parts/13_partX.md` (`§64.5` line 214); `planning/plan_parts/14_partXI.md` (`§72.7`, `BD-032` line 927; generator source `planning/plan_parts/gen_partXI/beads_a.txt` `registry`).
- **Category:** `consistency`
- **Severity:** `medium`
- **Rationale:** `12_partIX.md:731–733` omits four registry TOML files explicitly mandated elsewhere in the plan: `owner_rulings.toml` (`BD-001`), `human_budget.toml` (`BD-018`), `milestones.toml` (`BD-024`), and `tenants.toml` (`§47.5`, `§66.9`). In addition, `13_partX.md:214` writes `forl-gate-tolerances.toml` without the `registries/` prefix while `12_partIX.md:733` writes `gate tolerances`, and `BD-032` (`14_partXI.md:927`) parses `"every registries/*.toml"` without naming which beads author the schemas for `calendars`, `priority`, `units`, `verbs`, `questions`, `coverage`, `aliases`, `forl-gate-tolerances`, and `tenants`.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.7 Repository layout
-├── registries/             crates, loc_budget, lifts, refusals, calendars, priority, units, decision_classes,
-│                           human_acts, verbs, questions, oracles, unit_cards, sources, archive_snapshots,
-│                           gates (§66; INV-VV-06), coverage (§1.8), aliases (§60.9), gate tolerances (§64.5)
+├── registries/             owner_rulings (BD-001), human_budget (BD-018), crates (BD-023), milestones (BD-024),
+│                           loc_budget (BD-027), refusals (BD-031), aliases (§60.9), lifts (§60.5), calendars (BD-060),
+│                           priority (BD-060), units (BD-043), decision_classes (BD-079), human_acts (BD-079),
+│                           tenants (BD-331), verbs (BD-101/BD-196), questions (BD-196), oracles (BD-093),
+│                           unit_cards (BD-111), sources (BD-048), archive_snapshots (BD-002), gates (BD-086),
+│                           coverage (BD-101/BD-196), forl-gate-tolerances (§64.5, BD-088)
```

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §64.5 G-VV-RGR-05
-| G-VV-RGR-05 | M0 | Every tolerance lives in `forl-gate-tolerances.toml`, and inline magic numbers fail (INV-VV-02). Any material change, in either direction, needs matched clean and defective frozen cases and independent approval | ORC-14 tolerance raised from 1e−6 to 1e−2 silently / documented change passes |
+| G-VV-RGR-05 | M0 | Every tolerance lives in `registries/forl-gate-tolerances.toml`, and inline magic numbers fail (INV-VV-02). Any material change, in either direction, needs matched clean and defective frozen cases and independent approval | ORC-14 tolerance raised from 1e−6 to 1e−2 silently / documented change passes |
```

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §72.7 WP-WK0-02 (also update planning/plan_parts/gen_partXI/beads_a.txt `registry`)
-| BD-032 | 1 | `forl-registry`: bytes-in, typed-out registry parsers (FE-02) | BD-031 | Parsers for every `registries/*.toml` take `&[u8]`; file loading lives in S1/V. Test: L-2 finds no `std::fs` in the crate; 10⁴ fuzzed inputs per registry give typed errors and no panic. | e2e |
+| BD-032 | 1 | `forl-registry`: bytes-in, typed-out registry parsers (FE-02) | BD-031 | Parsers for every `registries/*.toml` listed in §60.7 take `&[u8]`; file loading lives in S1/V; binds the compiled `owner_rulings.toml` lint (planted `Ruled` row without ADR fails, complementing BD-001's Day-1 script). Test: L-2 finds no `std::fs` in the crate; 10⁴ fuzzed inputs per registry give typed errors and no panic. | e2e |
```

---

### R3-agy_1-24 — Fix undefined `UtcInstant`, deduplicate `PlannerModel`/`AccessClass`, and link `G-SUPPORT` ↔ `GRD-RET-SUPPORT`

- **Target:** `planning/plan_parts/09_partVI.md` (`§47.2` line 1457); `planning/plan_parts/03_partIII_a.md` (`§13.6` lines 218–224); `planning/plan_parts/08_partV.md` (`§35.3` line 345); `planning/plan_parts/13_partX.md` (`§66.9` line 745).
- **Category:** `correctness`
- **Severity:** `medium`
- **Rationale:** Three small type/identifier inconsistencies:
  1. `09_partVI.md:1457` writes `AccessEvent { ..., at: UtcInstant, ... }`, but `forl-types` (`12_partIX.md:137–147`) defines no `UtcInstant` type (and `chrono`/`time` are banned by `L-5`): UTC instants are `(TimeAxis::Utc, SimTimeNs)` or a `forl-types` `UtcNs(i64)` newtype.
  2. `03_partIII_a.md:219–223` re-declares `PlannerModel` (whose single home is `06_partIII_d.md:144`), and `08_partV.md:345` re-declares `AccessClass` (already defined in `06_partIII_d.md:119`).
  3. `G-SUPPORT` (`13_partX.md:745`, `forl-tankage`/`forl-assay`, `BD-303`) and `GRD-RET-SUPPORT` (`02_partII.md:352`, `FORL-REF-113`, `forl-claim`/`forl-qty`) both enforce support/additivity conservation yet never cross-reference each other.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §47.2 AccessEvent
-pub struct AccessEvent { session: SessionId, principal: PrincipalRef, seat: Option<SeatRef>, object: ObjectRef,
-    label: RightsLabel, purpose: VerbId, at: UtcInstant, outcome: Allowed | Refused(RefusalCode) }
+pub struct AccessEvent { session: SessionId, principal: PrincipalRef, seat: Option<SeatRef>, object: ObjectRef,
+    label: RightsLabel, purpose: VerbId, at: (TimeAxis /* Utc */, SimTimeNs), outcome: Allowed | Refused(RefusalCode) }
```

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ §13.6 Sealed truth, observation and the fitted planner
-```rust
-pub struct PlannerModel {                      // forl-plannermodel (M1); agent-visible
-    pub vectors: BTreeMap<UnitId, MultiBaseDeltaBase>,  // H₂ and iC₄ as negative co-feeds
-    pub fitted_at: FitPoint,                   // ThetaNominal | Stale { as_of: SimTimeNs } — never θ*
-    pub receipt: FitReceipt,                   // §24.5 is the single home: {doc, observations, theta_point, residual, method}
-}
-```
+`PlannerModel` (`forl-plannermodel`, M1, agent-visible; `vectors` with H₂ and iC₄ as negative co-feeds, `fitted_at`,
+`receipt`) has its single canonical definition in §24.5.
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §35.3 The move data model
-pub enum AccessClass { Actor, SeatRestricted(BTreeSet<SeatId>), CriticOnly, EvaluationOnly, Auditor }  // else 703
+// `AccessClass` (`Actor | SeatRestricted(BTreeSet<SeatId>) | CriticOnly | EvaluationOnly | Auditor`; else 703) has its single home in `forl-observe` (§24.4).
```

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.9 Gates minted in other Parts
-| G-SUPPORT | §20.6 | M1 | I | Refuses unregistered linear averages of intensive properties (volume-weighted S, linear RON); registered rules pass (C033) | blend refused | forl-tankage, forl-assay |
+| G-SUPPORT | §20.6 | M1 | I | Enforces GRD-RET-SUPPORT (FORL-REF-113, §8.5) on blends: refuses unregistered linear averages of intensive properties (volume-weighted S, linear RON); registered rules pass (C033) | blend refused (113) | forl-tankage, forl-assay |
```

---

### R3-agy_1-25 — Fix three Part XI bead snags (`BD-095` `NotTriggered` clause, `BD-296` `(a)–(h)` title, `BD-301` missing `BD-122` edge)

- **Target:** `planning/plan_parts/14_partXI.md` (`§70.17` line 307, `§72.2` line 745, `BD-296` line 1068, `BD-095` line 1079, `BD-301` line 1219; generator sources `planning/plan_parts/gen_partXI/beads_a.txt` L444, L459; `beads_b.txt` `worldcards`).
- **Category:** `correctness`
- **Severity:** `medium`
- **Rationale:** Three small but concrete execution snags in Part XI:
  1. `BD-095` (`14_partXI.md:1079`, conditional `SP-03-below-30`) is a hard dependency of non-conditional M1 exit blocker `BD-153` (`:1221`). Unlike `BD-040` (`:952`), neither `BD-095` nor `§72.2` (`:745`) states the negative-trigger `NotTriggered` closure rule (`≥ 30` closes `NotTriggered` citing `BD-094`'s receipt).
  2. `BD-296`'s title (`14_partXI.md:307, 1068`) says `(§49.8 (a)–(g))` while its own acceptance immediately checks `"Arms (a)–(h) of §49.8"` (including R2's arm `(h)`).
  3. `BD-301` (`14_partXI.md:1219`) states `"G-PS-05 resolves to BD-122's canonical sulfur-chain arm"`, yet `BD-122` is not an ancestor of `BD-301` (`BD-301` depends on `BD-147, BD-150, BD-302`), allowing `BD-301` to run before `BD-122` has produced its receipt.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §70.17 M0 exit inventory (regenerated from beads_a.txt L444 `rightsrec`)
-| BD-296 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(g)) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
+| BD-296 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(h)) | Pass, or Fail/Pending under its registered scoped disposition (named fallback; claims withheld) |
@@ §72.2 Conditional beads (also update beads_a.txt L459 `fspd` C line)
-| BD-095 | `SP-03-below-30` | BD-094 | BD-094 after one optimization cycle (M0): < 30 triggers | held; not offered by the ready-set selector |
+| BD-095 | `SP-03-below-30` | BD-094 | BD-094 after one optimization cycle (M0): < 30 triggers, ≥ 30 resolves NotTriggered citing BD-094's receipt | held; not offered by the ready-set selector |
@@ §72.7 WP-M0-08 & WP-M0-09 (also update beads_a.txt L444 `rightsrec`, L459 `fspd`)
-| BD-296 | 0 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(g)) | BD-035, BD-048, BD-092 | Arms (a)–(h) of §49.8 as written. Arm (a) regenerates Appendix I and the §48 cells byte-identically from `registries/sources.toml`, once the CSV carries D10-v2; until then (a) is a registered scoped Pending and (b)–(h) still gate M0. Liveness: one seeded failure per arm. Verify the PP consumer tags in arm (h) against §52.6. | gate refusal |
+| BD-296 | 0 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(h)) | BD-035, BD-048, BD-092 | Arms (a)–(h) of §49.8 as written. Arm (a) regenerates Appendix I and the §48 cells byte-identically from `registries/sources.toml`, once the CSV carries D10-v2; until then (a) is a registered scoped Pending and (b)–(h) still gate M0. Liveness: one seeded failure per arm. Verify the PP consumer tags in arm (h) against §52.6. | gate refusal |
@@ §72.7 WP-M0-09
-| BD-095 | 1 | F-SPD scoped fallback predicate: 60-bin basis, 4-hourly step (FE-03) *(conditional: SP-03-below-30)* | BD-094 | Opened only if BD-094 < 30; every claim needing the original threshold is marked unclaimed in `forl-claims.json`. | perf |
+| BD-095 | 1 | F-SPD scoped fallback predicate: 60-bin basis, 4-hourly step (FE-03) *(conditional: SP-03-below-30)* | BD-094 | Opened only if BD-094 < 30 (otherwise closed NotTriggered citing BD-094's receipt); when triggered, every claim needing the original threshold is marked unclaimed in `forl-claims.json`. | perf |
@@ §72.7 WP-M1-07 (also update beads_b.txt `worldcards` deps to include `g_sp04`)
-| BD-301 | 1 | G-PS-03/07/08/09 world and card gate records | BD-147, BD-150, BD-302 | G-PS-03 yield gaps in T-SP-GAP with an `IdentCert` per perturbation; G-PS-05 resolves to BD-122's canonical sulfur-chain arm; G-PS-07 L1 surrogates recover the L2 optimum (C127); G-PS-08's HT-severity arm (R2-cc_3-06). Liveness per gate. G-PS-09 exercises the FccGasoline post-treater lever. Keep unadmitted levers outside scored batteries. | gate study |
+| BD-301 | 1 | G-PS-03/07/08/09 world and card gate records | BD-147, BD-150, BD-302, BD-122 | G-PS-03 yield gaps in T-SP-GAP with an `IdentCert` per perturbation; G-PS-05 resolves to BD-122's canonical sulfur-chain arm; G-PS-07 L1 surrogates recover the L2 optimum (C127); G-PS-08's HT-severity arm (R2-cc_3-06). Liveness per gate. G-PS-09 exercises the FccGasoline post-treater lever. Keep unadmitted levers outside scored batteries. | gate study |
```

---

### R3-agy_1-26 — Fix broken internal citations (`§37.10` → `§37.9`, `IW-02` → `IW-01`, `ADR-018..026/027` → `ADR-018..028`)

- **Target:** `planning/plan_parts/08_partV.md` (`§35.7` line 542); `planning/plan_parts/05_partIII_c.md` (`§21.4` line 524); `planning/plan_parts/01_part0_partI.md` (`§0.3` line 97); `planning/plan_parts/15_appendices.md` (Appendix A line 13).
- **Category:** `correctness`
- **Severity:** `medium`
- **Rationale:** Four broken internal cross-references:
  1. `08_partV.md:542` cites `AuditCostColumns (§37.10)`, whereas line 492 in the same section correctly cites `AuditCostColumns (§37.9)` (`§37.10` is `"Failures, OPEN items, phases"`).
  2. `05_partIII_c.md:524` cites `IW-02` for mechanical-integrity damage mechanism cards (`forl-integrity`), whereas those cards are **`IW-01`** (as `05_partIII_c.md:714, 723, 728, 733, 742` all confirm).
  3. `01_part0_partI.md:97` lists `ADR-018..027` (omitting `ADR-028`, which splits `G-M4-CALIB-MECH`/`-CLAIM`), and `15_appendices.md:13` lists `ADR-018..026` (omitting both `ADR-027` Docket → Gazette and `ADR-028`).
- **Proposed Change:**

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §35.7 Handoffs and constraint passports
-  after the season ends, plus every injected-cause fixture. The cost is printed in `AuditCostColumns` (§37.10; R2
+  after the season ends, plus every injected-cause fixture. The cost is printed in `AuditCostColumns` (§37.9; R2
```

```diff
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ §21.4 Damage-mechanism cards
-validity checks. Card outputs enter as `ModelledUncalibrated` with `Estimated` colour pending qualification (§8.1,
-§8.2; IW-02).
+validity checks. Card outputs enter as `ModelledUncalibrated` with `Estimated` colour pending qualification (§8.1,
+§8.2; IW-01).
```

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §0.3 Stable ID prefixes
-| KILL, ADR, OPEN | `KILL-<AREA>-<NAME\|nn>`; `ADR-001..017` (R1) and `ADR-018..027` (spine); `OPEN-<AREA>-nn`; owner rulings `OPEN-OWN-01..21` |
+| KILL, ADR, OPEN | `KILL-<AREA>-<NAME\|nn>`; `ADR-001..017` (R1) and `ADR-018..028` (spine & lead ADRs); `OPEN-<AREA>-nn`; owner rulings `OPEN-OWN-01..21` |
```

```diff
--- a/planning/plan_parts/15_appendices.md
+++ b/planning/plan_parts/15_appendices.md
@@ Appendix A
-software. Where the fresh-eyes amendments (§9 of the spine, FE-01..33) or the lead ADRs (ADR-018..026) changed an R1
+software. Where the fresh-eyes amendments (§9 of the spine, FE-01..33) or the lead ADRs (ADR-018..028) changed an R1
```

---

### R3-agy_1-27 — Clean leaked drafting artifacts and working-tree paths from published plan body

- **Target:** `planning/plan_parts/03_partIII_a.md` (`§13.4` line 151); `planning/plan_parts/05_partIII_c.md` (`§20.10` lines 360–361); `planning/plan_parts/07_partIV.md` (`§31.5` line 999); `planning/plan_parts/08_partV.md` (`§38.7` line 1362, `§39.5` line 1495); `planning/plan_parts/10_partVII_appI.md` (`§48.2` line 65, `§49.8` line 874, Appendix I line 1720); `planning/plan_parts/12_partIX.md` (`§60.9` lines 811, 820, 887–890).
- **Category:** `clarity`
- **Severity:** `medium`
- **Rationale:** `assemble.py` strips only fenced `DRAFTER NOTES` blocks, leaving internal drafter IDs (`D2`, `D5`, `D13`), inline `(DRAFTER NOTES)`, a lead-triage table heading (`"Proposal mapping for the lead"`), and ephemeral working-tree paths (`planning/plan_parts/INTEGRATION_NOTES.md`, `planning/plan_parts/gen_appendixI/`) inside the assembled plan body. Fresh implementing agents should see durable section references, upstream ask IDs, and in-tree `xtask` paths.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/03_partIII_a.md
+++ b/planning/plan_parts/03_partIII_a.md
@@ §13.4 M1 truth table
-| Reformer | L1 severity-indexed | L0 | Smith 4-reaction on P/N/A projected from `mths-n-v1` (ORC-23) | Ancheyta-type C6–C11 on MTHS | L2 = Smith P/N/A (FE-28; DR-X4-14); B1's "Smith on MTHS" is an erratum recorded in `planning/plan_parts/INTEGRATION_NOTES.md` |
+| Reformer | L1 severity-indexed | L0 | Smith 4-reaction on P/N/A projected from `mths-n-v1` (ORC-23) | Ancheyta-type C6–C11 on MTHS | L2 = Smith P/N/A (FE-28; DR-X4-14; corrects B1's "Smith on MTHS" erratum) |
```

```diff
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ §20.10 Invariants, gates, kills and refusals
-Refusals used: 101–105 (closure), 110, 111, 112 (bare grade name), 403, 510, 704; 116 and 209 (canonical per §60.9) (DRAFTER
-NOTES).
+Refusals used: 101–105 (closure), 110, 111, 112 (bare grade name), 116, 209, 403, 510, 704 (canonical per §60.9).
```

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ §31.5 Hedging
-  computed FORL-side and posted to the C0 ledger until FA supports it [U]. The OCI-support ask is recorded in `planning/plan_parts/INTEGRATION_NOTES.md`.
+  computed FORL-side and posted to the C0 ledger until FA supports it [U] (routed alongside UA-FORL-14..16 in App. G.1).
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §38.7 The first claim, GATE-Q001, and the M1 power rule
-   fewer than three families can be powered (FE-04). Rank transfer to real sites stays OPEN. D13 owns the canonical
-   GATE-Q001 row (FE-06).
+   fewer than three families can be powered (FE-04). Rank transfer to real sites stays OPEN. Part X §66.4 owns the
+   canonical G-Q001 row (FE-06).
@@ §39.5 W2 and W3
-  - deferral approval and custody tickets (`HA-DEFER-APPROVE`, `HA-CUSTODY-TICKET`; D5's new ids).
+  - deferral approval and custody tickets (`HA-DEFER-APPROVE`, `HA-CUSTODY-TICKET`; §20.8, §21.12).
```

```diff
--- a/planning/plan_parts/10_partVII_appI.md
+++ b/planning/plan_parts/10_partVII_appI.md
@@ §48.2 Conventions
-- **Regeneration.** Appendix I and the §48 per-family Grain, Cadence, From and Status cells are generated, not
-  hand-kept, once G-DATA-RIGHTS-01 (a) holds: the regeneration path is the generator preserved at
-  `planning/plan_parts/gen_appendixI/` (see the Appendix I header). Until then the hand-edited D10-v2 cells are
-  authoritative.
+- **Regeneration.** Appendix I and the §48 per-family Grain, Cadence, From and Status cells are generated, not
+  hand-kept, once G-DATA-RIGHTS-01 (a) holds, via in-tree `xtask gen-appendix-i` (see the Appendix I header). Until
+  then the hand-edited D10-v2 cells are authoritative.
@@ §49.8 G-DATA-RIGHTS-01(a)
-  registry. The regeneration path is the generator preserved at `planning/plan_parts/gen_appendixI/gen_appendix_i.py`
-  (it reads `planning/research/R5_public_data_catalog.csv`), moved in-tree as `xtask gen-appendix-i` at M0. Its
+  registry. At M0 the catalogue generator (`xtask gen-appendix-i`, BD-296, ported from the session seed script over
+  `planning/research/R5_public_data_catalog.csv`) owns regeneration. Its
@@ Appendix I header
-- **Regeneration path.** `planning/plan_parts/gen_appendixI/gen_appendix_i.py` reads
-  `planning/research/R5_public_data_catalog.csv` and writes these rows and counts; the Part VII text it was assembled
-  with is in the same folder (fragments `p1`..`p7`). Its built-in rights map is D10-v1. **Before any regeneration the
+- **Regeneration path.** At M0 `xtask gen-appendix-i` (BD-296, ported from the session seed script over
+  `planning/research/R5_public_data_catalog.csv`) writes these rows and counts. The seed script's built-in rights map
+  is D10-v1. **Before any regeneration the
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.9 The refusal registry
-| **113** | **support_or_additivity_mismatch** | Law | 3 | forl-claim, forl-qty | D2 GRD-RET-SUPPORT |
+| **113** | **support_or_additivity_mismatch** | Law | 3 | forl-claim, forl-qty | §8.5 GRD-RET-SUPPORT |
@@ §60.9 The refusal registry
-| **207** | **uu_term_inadmissible** (a decision-facing claim without exactly one admissible `UuTerm`) | Evidence | 3 | forl-claim | D2 GRD-RET-UU |
+| **207** | **uu_term_inadmissible** (a decision-facing claim without exactly one admissible `UuTerm`) | Evidence | 3 | forl-claim | §8.5 GRD-RET-UU |
@@ §60.9 Proposal mapping heading
-**Proposal mapping for the lead (codes proposed in other parts → canonical).** Families follow the kind: 1xx is a
-law of conservation, reconciliation or plant operation; 2xx is a claim that lacks the evidence it asserts.
-
-| Proposed in | As proposed | Key | Canonical | Exit | Why |
+**Refusal-code collision and remapping index (settled).** Families follow the kind: 1xx is a law of conservation,
+reconciliation or plant operation; 2xx is a claim that lacks the evidence it asserts.
+
+| Source section | Draft code | Key | Canonical | Exit | Rationale |
```

---

### R3-agy_1-28 — Strip stale `proposed` and `(§59–§60 follow-up)` tags from already-ratified codes, classes, and crate features

- **Target:** `planning/plan_parts/02_partII.md` (`§8.5` line 352); `planning/plan_parts/05_partIII_c.md` (`§20.3` lines 86–87, `§20.5` lines 165–166, `§21.11` line 689, `§21.12` line 704, `§23.4` lines 1101–1102, `§23.10` line 1195); `planning/plan_parts/07_partIV.md` (`§32.5` lines 1197–1198); `planning/plan_parts/08_partV.md` (`§35.2` lines 307, 310, `§38.5` line 1306); `planning/plan_parts/09_partVI.md` (`§41.5` line 221, `§43.3` line 681); `planning/plan_parts/11_partVIII.md` (`§56.4` line 572).
- **Category:** `clarity`
- **Severity:** `medium`
- **Rationale:** Refusal codes `113`, `116`, `209`, and `409` are already canonical in `12_partIX.md` `§60.9` (`:811, 814, 822, 832`); `DC-ROSTER` and `DC-CAT-TA-TIME` are already registered in `decision_classes.toml` (`09_partVI.md:136`, `§44.6`); `DecisionCard` is canonical in `forl-gym-contract` (`09_partVI.md:681`); and `forl-unitops`'s M2 test-only `oracle-only` feature is already landed in `12_partIX.md:617, 685`. Retaining `(proposed)` and `(§59–§60 follow-up)` invites a fresh implementing agent to treat settled items as blocked pending an ADR.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/02_partII.md
+++ b/planning/plan_parts/02_partII.md
@@ §8.5 Guard table
-| GRD-RET-SUPPORT | Aggregation respects support and additivity | Refuse (FORL-REF-113 `support_or_additivity_mismatch`, proposed) |
+| GRD-RET-SUPPORT | Aggregation respects support and additivity | Refuse (FORL-REF-113 `support_or_additivity_mismatch`, §60.9) |
```

```diff
--- a/planning/plan_parts/05_partIII_c.md
+++ b/planning/plan_parts/05_partIII_c.md
@@ §20.3 Segregation
-line last used for high-sulfur diesel without a flush) is refused on the real surface (`FORL-REF-116
-segregation_violation`, proposed) and is a hard-requirement breach in the gym (`FORL-REF-704`). Contamination is
+line last used for high-sulfur diesel without a flush) is refused on the real surface (`FORL-REF-116
+segregation_violation`, §60.9) and is a hard-requirement breach in the gym (`FORL-REF-704`). Contamination is
@@ §20.5 MPMS chain
-`CustodyGrade::NonCustody{reason: LicensedTableMissing}`, and any custody-grade claim is refused (`FORL-REF-209
-custody_grade_without_licensed_table`, proposed; OPEN-SP-5; OPEN-OWN-04 default "open equations plus user-table
+`CustodyGrade::NonCustody{reason: LicensedTableMissing}`, and any custody-grade claim is refused (`FORL-REF-209
+custody_grade_without_licensed_table`, §60.9; OPEN-SP-5; OPEN-OWN-04 default "open equations plus user-table
@@ §21.11 Turnaround timing shift
-- **DESIGN (new; DC-CAT-TA-TIME, proposed).** A *timing shift* is a separate lever. It moves a planned turnaround by
+- **DESIGN (`DC-CAT-TA-TIME`, §44.6).** A *timing shift* is a separate lever. It moves a planned turnaround by
@@ §21.12 Decision classes
-| Turnaround timing shift: ±Δ ≤ Δ_max inside a fixed cycle, scope and interval fixed (market-observable value; hazard Δ computed below δ) | DC-CAT-TA-TIME (proposed) | Planner, Reliability | A1–A2 | HA-MOC-APPROVE |
+| Turnaround timing shift: ±Δ ≤ Δ_max inside a fixed cycle, scope and interval fixed (market-observable value; hazard Δ computed below δ) | DC-CAT-TA-TIME | Planner, Reliability | A1–A2 | HA-MOC-APPROVE |
@@ §23.4 Hours rule
-  without an exception is `FORL-REF-704`; on a real surface FORL refuses to emit the plan (`FORL-REF-409
-  hours_rule_breach`, proposed).
+  without an exception is `FORL-REF-704`; on a real surface FORL refuses to emit the plan (`FORL-REF-409
+  hours_rule_breach`, §60.9).
@@ §23.10 Decision classes
-| Shift pattern, crew size, overtime policy | DC-ROSTER (proposed) | Planner (Ops, Reliability seasons) | A1; MOOC at California sites | HA-MOOC-CERT; HA-HOURS-EXCEPTION |
+| Shift pattern, crew size, overtime policy | DC-ROSTER (§44.6) | Planner (Ops, Reliability seasons) | A1; MOOC at California sites | HA-MOOC-CERT; HA-HOURS-EXCEPTION |
```

```diff
--- a/planning/plan_parts/07_partIV.md
+++ b/planning/plan_parts/07_partIV.md
@@ §32.5 Turnarounds as capital
-`forl-workforce`). A timing shift inside ±Δ_max with interval and scope fixed is split out as `DC-CAT-TA-TIME`
-(proposed; §21.11–§21.12); larger shifts are deferrals subject to FOIL-1 and FE-21's four checks. Deferral moves risk into hazard: `forl-integrity` (M4) turns a deferral into a changed failure
+`forl-workforce`). A timing shift inside ±Δ_max with interval and scope fixed is split out as `DC-CAT-TA-TIME`
+(§21.11–§21.12, §44.6); larger shifts are deferrals subject to FOIL-1 and FE-21's four checks. Deferral moves risk into hazard: `forl-integrity` (M4) turns a deferral into a changed failure
```

```diff
--- a/planning/plan_parts/08_partV.md
+++ b/planning/plan_parts/08_partV.md
@@ §35.2 Seat table
-| Planner | — / monthly, intra-month trigger | monthly plan (slate, unit rates, product slate); delta-base update; catalyst-timing recommendation; staffing plan | DC-OPS (plan targets), DC-FCST, DC-DQ, DC-CAT-TA (recommend), DC-CAT-TA-TIME (proposed, §21.11; M4), DC-ROSTER (proposed, §23) | plan within unit envelopes; no plan on a disabled constraint | plan-vs-actual gap decomposition (a column, not a price) | M1 |
+| Planner | — / monthly, intra-month trigger | monthly plan (slate, unit rates, product slate); delta-base update; catalyst-timing recommendation; staffing plan | DC-OPS (plan targets), DC-FCST, DC-DQ, DC-CAT-TA (recommend), DC-CAT-TA-TIME (§21.11; M4), DC-ROSTER (§23, §44.6) | plan within unit envelopes; no plan on a disabled constraint | plan-vs-actual gap decomposition (a column, not a price) | M1 |
@@ §35.2 Seat table
-| Reliability | condition-alarm thresholds / weekly, quarterly, multi-year | work-order priority; **buy inspection**; deferral request; turnaround scope and timing; spares | DC-WO, DC-DEFER, DC-CAT-TA, DC-CAT-TA-TIME (proposed, §21.11) | RBI inspection due dates unless a deferral is approved by a principal (E094) | maintenance cost; condition-reserve Δ (via the mark) | M4 |
+| Reliability | condition-alarm thresholds / weekly, quarterly, multi-year | work-order priority; **buy inspection**; deferral request; turnaround scope and timing; spares | DC-WO, DC-DEFER, DC-CAT-TA, DC-CAT-TA-TIME (§21.11) | RBI inspection due dates unless a deferral is approved by a principal (E094) | maintenance cost; condition-reserve Δ (via the mark) | M4 |
@@ §38.5 Lever-specific power
-| Turnaround timing shift (`DC-CAT-TA-TIME`, proposed; ±Δ ≤ Δ_max, scope and interval fixed, §21.11) | TOY `$8.4–14M/event` [U]; price-driven window margin | Battery-dependent (CRN-paired like planning levers, subject to C072's price-exposure caveat) | Battery-dependent | TOY [U]; price-driven; activation per the rule below from M4 (hazard Δ computed below δ; FE-16 unchanged) |
+| Turnaround timing shift (`DC-CAT-TA-TIME`, §21.11, §44.6; ±Δ ≤ Δ_max, scope and interval fixed) | TOY `$8.4–14M/event` [U]; price-driven window margin | Battery-dependent (CRN-paired like planning levers, subject to C072's price-exposure caveat) | Battery-dependent | TOY [U]; price-driven; activation per the rule below from M4 (hazard Δ computed below δ; FE-16 unchanged) |
```

```diff
--- a/planning/plan_parts/09_partVI.md
+++ b/planning/plan_parts/09_partVI.md
@@ §41.5 Seat table
-| Planner | `explain` | DC-OPS (plan targets), DC-FCST, DC-ROSTER (proposed, §23) |
+| Planner | `explain` | DC-OPS (plan targets), DC-FCST, DC-ROSTER (§23, §44.6) |
@@ §43.3 DecisionCard
-pub struct DecisionCard {                    // forl-gym-contract (proposed); identical in both universes
+pub struct DecisionCard {                    // forl-gym-contract; identical in both universes
```

```diff
--- a/planning/plan_parts/11_partVIII.md
+++ b/planning/plan_parts/11_partVIII.md
@@ §56.4 Oracle-only slice before RECONV
-scored lanes. The proposed crate home is a test-only `forl-unitops` feature (§59–§60 follow-up). At M3 exit record
+scored lanes. It lives behind `forl-unitops`'s M2 test-only `oracle-only` feature (§60.3–§60.4). At M3 exit record
```

---

## Low-Severity Proposals

### R3-agy_1-29 — Fix broken Markdown code-span/table syntax (`` `seed-v1§ ``) in Part I `§1.7`

- **Target:** `planning/plan_parts/01_part0_partI.md` (`§1.7` line 364).
- **Category:** `clarity`
- **Severity:** `low`
- **Rationale:** Line 364 contains an unclosed inline backtick and a stray section sign (``FS's `seed-v1§ | G-SUB-PACK``), which corrupts inline-code formatting across the remainder of the Markdown table row in rendered viewers.
- **Proposed Change:**

```diff
--- a/planning/plan_parts/01_part0_partI.md
+++ b/planning/plan_parts/01_part0_partI.md
@@ §1.7 Four tensions
-| Expand FrankenSim's materials database | Siblings are read-only to this program | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1§ | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29) |
+| Expand FrankenSim's materials database | Siblings are read-only to this program | ADR-022: consume, never fork; `forl-refining-v1-*` packs through FrankenSim's own pack path; `UA-FORL-nn` asks include domain-general cards for FS's `seed-v1` | G-SUB-PACK; GATE-M3-MATDB; PK-10 (§54.8) | OPEN-OWN-02 and -04 gate FORL pack emission. FS owns upstream card acceptance (UA-FORL-29) |
```

---

### R3-agy_1-30 — Fix `R0 parity` typo to `RCN0 parity` in Part III-d `§27.8`

- **Target:** `planning/plan_parts/06_partIII_d.md` (`§27.8` line 1037).
- **Category:** `clarity`
- **Severity:** `low`
- **Rationale:** Line 1037 writes `G-M2P-PARITY: R0 parity, with all deltas explained;`. `R0` is a reversibility class (`REV0`), whereas reconciliation parity is `RCN0 parity` (as written at `06_partIII_d.md:903, 1028` and `13_partX.md:636`).
- **Proposed Change:**

```diff
--- a/planning/plan_parts/06_partIII_d.md
+++ b/planning/plan_parts/06_partIII_d.md
@@ §27.8 Reconciliation levels and RCN0 parity
-  - G-M2P-PARITY: R0 parity, with all deltas explained;
+  - G-M2P-PARITY: RCN0 parity, with all deltas explained;
```
