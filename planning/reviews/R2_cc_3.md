# R2 review, pane cc_3 (Claude): Parts IX, X and XI

**Scope.** `planning/plan_parts/12_partIX.md` (§57–§63), `13_partX.md` (§64–§69) and `14_partXI.md` (§70–§72). Part XI
is generated. Every Part XI diff below quotes `14_partXI.md` lines, as the brief requires, and names the
`gen_partXI/` source where the change has to land: `beads_a.txt` (WK0/M0), `beads_b.txt` (M1), `beads_c.txt` (M2–M6),
`tmpl.md` (§70–§72 prose) or `gen.py` (generator and lints). Never hand-edit `14_partXI.md`.

**Method.**
- Read the three part files in full. Read `planning/PLAN_SPINE.md` §6 and §9, the R1 dispositions (`R1_G4`, `R1_cod_1`,
  `R1_SWEEP`) and the round-2 follow-ups already routed into 12–15 (`R2_SWEEP_01_11.md` §4, the three R2 dispositions).
- Wrote and ran read-only scripts:
  - the §66 table cross-check (151 gate rows against `14_partXI.md`);
  - a critical-path calculator over the §72.7 bead tables;
  - `python3 check_beads.py`: 289 beads, 673 edges, 0 dups, unknown deps, cycles or later-phase deps.
- Grepped the assembled plan (18,446 lines) for every cross-part check.
- Checked sibling claims read-only:
  - asupersync at tag `v0.7.0` = `d6364ac476b51b5dea9abeb10d7897d96ac8fba3`;
  - `LICENSE` heads of ten suite repos;
  - `frankensearch/Cargo.toml` at `8de81f7f`.

**Not re-proposed** (already applied, rejected or routed):
- **BD-169 foil rule.** Routed as R2 FU-03 / N-22 (agy-06).
- **BD-203 G-SG-02 denominator.** Routed as N-20 (cc_2-12). R1 cod_1-22 marked this applied, but BD-203 still carries
  "30 tasks … ≥ 16/20". The disposition was wrong, and N-20 now fixes it.
- **G-DATA-CADENCE-01 and the `IngestSchedule` watchdog.** agy-16 / FU-21. R2-cc_3-05 adds the missing ingest beads and
  plugs them into that schedule; it does not redesign cadence.
- **The §63.6 seal-key re-keying.** FU-02 / N-21. R2-cc_3-02 is compatible with it: it supplies the entropy that
  `ArenaSecret` needs.
- **Settled.** 935 = `opt_backend_not_admitted`; the G-SP-03a/b split; the ADR-028 split; 702 keeps one code with a
  subcase (R2-cc_3-17 keeps that); OPEN-TIME-01 kept as an alias (R1 cc_2-14).

**Spine.** No proposal reopens a spine decision. R2-cc_3-09 narrows OPEN-OWN-17 back to FE-17's own wording (Clarabel
and non-suite solvers). The FD-21 and CSPRNG arms were added in drafting, not in the spine.

**Counts.** 27 proposals: 3 critical, 9 high, 10 medium, 5 low.

| # | Sev | Title |
|---|---|---|
| 01 | critical | 45 M0/M1 gates have no producer bead; exit inventories cannot see them |
| 02 | critical | The M1 exit is unreachable under the OPEN-SEC-02 default; asupersync 0.7.0 already ships the entropy source |
| 03 | critical | Part XI still runs the retired G-WAR-04 predicate; add a predicate-binding lint |
| 04 | high | G-RT-01 runs ahead of its slices, and BD-042 carries a different predicate under its name |
| 05 | high | No bead ingests WPSR, PSM, EIA spot, CER runs/apportionment or the HCW1 inputs; the M1 hindcast gate has no data |
| 06 | high | Three M1 gates are owned by crates created at M4 |
| 07 | high | §69 is not framed for a fast owner decision: no decide-by, recommendation, cost or reversibility |
| 08 | high | `registries/owner_rulings.toml`: one machine-readable home for rulings; dedupe §70.2 rule 7 |
| 09 | high | OPEN-OWN-17 bundles three decisions; FD-21 duplicates OPEN-OWN-19 |
| 10 | high | The world, gym and arena chain waits on every L1 card; build an L0 walking skeleton, upgrade rungs through G-SP-ADMIT |
| 11 | high | Reliability and turnaround levers (≈ 35% of value) have no truth-plausibility measurement path |
| 12 | high | "PD matrix at 8/8" cannot pass at M0 or M1, and nothing produces it |
| 13 | medium | Gate G-RT-01 on asupersync's DPOR explorer coverage, not on a fixed seed range |
| 14 | medium | G-M2P-FINDING cannot fail; add a salted-finding liveness arm |
| 15 | medium | G-M5-ADOPT and KILL-M5-SCALE count different things and leave a dead zone |
| 16 | medium | OPEN-DEL-03 / BD-078 contradicts §66.3 and the M0 inventory |
| 17 | medium | 702 `same_tick_conflict` exits 2 ("usage"); give it a per-subcase exit and a typed re-plan fix |
| 18 | medium | Dedupe: §70.12 restates §60.4 and has drifted; G-SP-08 exists in three copies |
| 19 | medium | G-M1-ORACLES and G-M1-GYM-POWER duplicate other gates under new ids |
| 20 | medium | Bead-size lint derived from `loc_budget.toml` |
| 21 | medium | BD-086 contradicts §65.4 lint 6 |
| 22 | medium | The licence rider is on every suite pin, not only asupersync |
| 23 | low | §71.2 rule 4: bets live in §3, not §68 |
| 24 | low | §70.4 cites §25.8 for the ≈ 473 derivation; it is in §24.9 |
| 25 | low | §62.6 says `catalog`; the receipt field is `catalogue` |
| 26 | low | §57.9 G-TIME-01 restates same-tick tests and asks for a 300-year span on a ±292.27-year type |
| 27 | low | KILL-RT-01's "one cycle" is undefined |

---

## Critical

### R2-cc_3-01 · critical · correctness / architecture: 45 M0/M1 gates have no producer bead, and the exit inventories cannot see them

- **Target.** `14_partXI.md`:
  - §71.2 rule 4 «A phase arm with no producer and no registered scoped disposition is a defect»;
  - §70.17 (generated inventories);
  - the §72 WP table.
- **Lands in.** `gen_partXI/tmpl.md` (rule 4), `gen_partXI/gen.py` (new lint and gate-level inventories), and WP headers
  plus new beads in `gen_partXI/beads_a.txt` and `beads_b.txt`.

**Rationale.**

*Evidence.* A read-only script read every gate row in §66.2–§66.9 (151 rows) and searched `14_partXI.md` for each id.
64 ids never appear. 45 of them are M0 or M1 gates:
- **M0 (10):** G-QTY-01, G-TIME-01, G-NUM-01, G-STORE-01, G-RET-01, G-RET-02, G-RET-03, G-DATA-RIGHTS-01,
  G-DATA-GUARD-01, GRD-PUB-01..06.
- **M1 (35):** G-M1-ORACLES, G-M1-GYM-POWER, G-RET-04..07, G-SP-ADMIT, G-CRUDE-01, G-PS-01..08, G-EMS-01/02,
  G-TANK-01/02/04, G-SUPPORT, G-INTEG-02, G-HSE-01..03, G-WF-04, G-SR-IDENT, G-CLK-ORDER, G-CLK-AXIS, G-PLAN-SURR,
  G-TIE-LIFT, G-REG-02, G-SG-06, G-SEC-01.
- **Also missing:** G-MKT-06 (needed "before any Day-clock battery", and BD-283 forks on the Day clock at M1),
  G-SUB-REPLAY (M1+) and G-SUB-FA-RECON/-PERF (the M1–M2 prequal).
- **Tier rows.** The §64.12 rows are just as absent: RG0-01..07, RG1-01/02, RG3-01..06, RG4-01..03, RG5-02/03,
  RGV-01..03, RGO-01..04 and RGX-01/-04..-06 have zero mentions in Part XI. PD-01..08 have none (R2-cc_3-12).

*Why it blocks the M0 and M1 exits.*
- `gen.py` builds each §70.17 inventory from the exit bead's direct dependencies (the `for d in b["deps"]` loop), so a
  gate no bead names is invisible to BD-104 and BD-213.
- A swarm can therefore close the M0 exit without ever running G-QTY-01, G-TIME-01 or G-RET-01, all three marked "no
  M0 exit" in §66.9.
- The fail consequence is dead text, so these gates cannot fail (focus question 2). Rule 4 already calls this "a defect
  of this Part", but nothing enforces it.
- At M1, G-SR-IDENT ("battery does not freeze"), G-TANK-01 and G-HSE-03 ("the battery does not publish") gate the very
  battery G-Q001 runs on, and no bead produces them.

*Most of the fix is naming.* Much of the content already sits in beads under other names:
- BD-030 is part of G-TIME-01;
- BD-034 is part of G-STORE-01;
- BD-043/044 feed G-QTY-01;
- BD-047/048/051 cover G-RET-01 and G-RET-03;
- BD-073 is part of GRD-PUB;
- BD-090 is the `check-libm` half of G-NUM-01;
- BD-139 is the 812 half of G-REG-02;
- BD-176 has the provenance for G-TIE-LIFT;
- BD-181 is the `blame_gap` work of G-SG-06;
- BD-206 is G-SP-02.

*Some predicates have no content anywhere in Part XI* (grep):
- G-RET-05, G-RET-06, G-RET-07: misspecified world, Clopper–Pearson null runs, REFCLASS;
- G-HSE-01..03: PSE Tier 1/2, NSPS Ja / MACT CC, under-reporting foil;
- G-SEC-01: three-verifier vectors and the single-use race;
- G-SR-IDENT (`IdentCert`) and G-CLK-ORDER (adjacent-class swap);
- G-CRUDE-01 (ORC-05/06/07/11) and G-EMS-01 (ORC-27/28, AP-42);
- G-TANK-01 (order invariance and heel), G-TANK-04 (linefill), G-SUPPORT (the linear-RON refusal).

**Design.**
1. **`gate=` on bead headers.** Example: `@ rt01 | 1 | coresel runtime | gate | id=42 gate=INV-RT-03,scoped_cpu`.
   The field takes several values with optional arms (`G-RT-01:M0`). It sits beside the existing `id=`, `xv=` and
   `ex=` flags.
2. **Lint L-GATE in `gen.py`.**
   - Parse the §66.2–§66.9 and §64.5 phase columns from `13_partX.md`. Once BD-086's `registries/gates.toml` exists,
     read that instead.
   - Refuse to generate when a gate (or arm) whose phase is ≤ P has no producer of phase ≤ P and no `scoped=`
     registration.
   - Rows marked "cited only" (G-DISC) are exempt, because they already fail closed.
3. **Gate-level inventories.** §70.17 lists gate → producer → permitted verdict. The exit bead gains an edge to every
   producer.
4. **Small gate-record beads** (below). Each one runs the §66 predicate with its planted defect and honest control, on
   content the existing beads build.

The bead numbers here are provisional (BD-290 onward). Other round-2 follow-ups also append beads, so the integrator
assigns the final numbers. BD-295 and BD-311 belong to R2-cc_3-04, BD-298 to -12, BD-302 to -10, BD-309 to -06, BD-312
and BD-313 to -05, BD-314 and BD-315 to -11.

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/tmpl.md, §71.2)
+++ b/planning/plan_parts/14_partXI.md
@@ §71.2 rule 4 @@
-4. Gates resolve to §66 plus its explicit delegation of the G-VV tier gates to §64.5; kills to §67, bets to §68,
-   ruling ids to §69 and refusals to §60.9. WP, acceptance and exit tables use canonical ids; local evidence is named
-   by its producer bead or receipt path. A phase arm with no producer and no registered scoped disposition is a defect
-   of this Part. This Part only schedules them.
+4. Gates resolve to §66 plus its explicit delegation of the G-VV tier gates to §64.5; kills to §67, bets to §3 (bets
+   that act as kills: §67.4), ruling ids to §69 and refusals to §60.9. WP, acceptance and exit tables use canonical
+   ids; local evidence is named by its producer bead or receipt path. **Every §66 or §64.5 gate, and every phase arm,
+   whose phase is ≤ P has a producer bead of phase ≤ P that names it in its `gate=` field, or a registered scoped
+   disposition. `gen.py` refuses to generate otherwise** (lint L-GATE; it reads the §66.2–§66.9 and §64.5 phase
+   columns until `registries/gates.toml` exists, then the registry; "cited only" rows are exempt because they fail
+   closed). Each §70.17 inventory lists gates, not only the exit bead's direct dependencies. This Part only schedules
+   them.
```

```diff
--- a/planning/plan_parts/gen_partXI/gen.py
+++ b/planning/plan_parts/gen_partXI/gen.py
@@ generated exit inventories (§70.17) — sketch; the names follow gen.py's own (idx, beads, XV, ORD) @@
     for d in b["deps"]:
         p_ = idx[d]
         cls = "exit" if p_["exit"] else (p_["xv"] or ("cond" if p_["cond"] else "pass"))
         ex_out.append(f"| {p_['bd']} | {title_cell(p_)} | {XV[cls]} |")
+    # L-GATE (R2-cc_3-01): every registered gate or arm due at this exit has a producer, or a scoped registration
+    for g in gates_due(b["exit"]):        # parsed from 13_partX.md §66.2–§66.9 and §64.5 (later: registries/gates.toml)
+        prods = [p for p in beads if g.key in p["gates"] and ORD[phase_of(p)] <= ORD[b["exit"]]]
+        if not prods and g.key not in SCOPED:
+            raise SystemExit(f"L-GATE: {b['bd']} exit: {g.key} ({g.phase}) has no producer and no scoped disposition")
+        for p in prods:
+            ex_out.append(f"| {p['bd']} | {g.key} | {XV[p['xv'] or 'pass']} |")
```

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in the "# WP-…" header lines of gen_partXI/beads_a.txt and beads_b.txt)
+++ b/planning/plan_parts/14_partXI.md
@@ §72 WP table (gates column; bead ranges regenerate) @@
-| WP-M0-02 | Quantities and wire | Piperack, Flange | M0 | forl-qty, forl-wire | M0-01 | G-SUB-RESOLVE (qty arm) | BD-043–BD-045 (3) |
+| WP-M0-02 | Quantities and wire | Piperack, Flange | M0 | forl-qty, forl-wire | M0-01 | G-SUB-RESOLVE (qty arm), G-QTY-01 | BD-043–BD-045, BD-290 (4) |
-| WP-M0-03 | Retain M0: claims and M0-FORECAST | Retain | M0 | forl-claim (forecast registrations live in claim + store) | M0-02 | G-M0-FORECAST | BD-046–BD-051 (6) |
+| WP-M0-03 | Retain M0: claims and M0-FORECAST | Retain | M0 | forl-claim (forecast registrations live in claim + store) | M0-02 | G-M0-FORECAST, G-RET-01..03 | BD-046–BD-051, BD-292 (7) |
-| WP-M0-04 | Cutpoint and Tieout core | Cutpoint, Tieout, Shadow Refinery | M0 | forl-basis, forl-stream, forl-balance, forl-clock | M0-03 | C0 cross-ISA replay; R1 ADR-017 property test | BD-052–BD-061 (10) |
+| WP-M0-04 | Cutpoint and Tieout core | Cutpoint, Tieout, Shadow Refinery | M0 | forl-basis, forl-stream, forl-balance, forl-clock | M0-03 | C0 cross-ISA replay; R1 ADR-017 property test; G-TIME-01; G-NUM-01 | BD-052–BD-061, BD-291, BD-293 (12) |
-| WP-M0-06 | Crosswalk, site table and fidelity | Fenceline | M0 | forl-crosswalk, forl-public (site table) | M0-05 | G-M0-CROSSWALK, G-M0-FIDELITY | BD-070–BD-078 (9) |
+| WP-M0-06 | Crosswalk, site table and fidelity | Fenceline | M0 | forl-crosswalk, forl-public (site table) | M0-05 | G-M0-CROSSWALK, G-M0-FIDELITY, G-DATA-RIGHTS-01, G-DATA-GUARD-01 (GRD-PUB-01..06) | BD-070–BD-078, BD-296, BD-297 (11) |
-| WP-M1-02 | Pipestill L1 world | Pipestill | M1 | forl-unitops, forl-flowsheet, forl-emissions (`co2-so2`) | M1-01 | G-SP-01, G-SP-04 | BD-111–BD-122 (12) |
+| WP-M1-02 | Pipestill L1 world | Pipestill | M1 | forl-unitops, forl-flowsheet, forl-emissions (`co2-so2`) | M1-01 | G-SP-01, G-SP-04, G-SP-ADMIT, G-CRUDE-01, G-PS-01..08, G-EMS-01/02 | BD-111–BD-122, BD-300–BD-302, BD-304 (16) |
-| WP-M1-03 | Gantry and the C0 ledger | Gantry, Treasury | M1 | forl-tankage, forl-ledger, forl-fa-bridge (prequal) | M0-04 | G-FA (non-blocking prequal) | BD-123–BD-126, BD-282 (5) |
+| WP-M1-03 | Gantry and the C0 ledger | Gantry, Treasury | M1 | forl-tankage, forl-ledger, forl-fa-bridge (prequal) | M0-04 | G-FA (non-blocking prequal; G-SUB-FA-RECON/-PERF arms), G-TANK-01/02/04, G-SUPPORT | BD-123–BD-126, BD-282, BD-303 (6) |
-| WP-M1-05 | Retain M1: calibration scoring | Retain | M1 | forl-calib (`scoring`) | M0-03 | M0 forecasts scored | BD-131–BD-132 (2) |
+| WP-M1-05 | Retain M1: calibration scoring | Retain | M1 | forl-calib (`scoring`) | M0-03 | M0 forecasts scored, G-RET-04..07 | BD-131–BD-132, BD-299 (3) |
-| WP-M1-07 | Shadow Refinery: sealed worlds | Shadow Refinery, Shakedown | M1 | forl-gym-contract, forl-truth, forl-observe, forl-events, forl-plannermodel, forl-world, forl-scenario | M1-02, M1-03, M1-04, M1-06 | G-SP-01/03/05/06/07/08, G-REG-01 | BD-140–BD-157, BD-283 (19) |
+| WP-M1-07 | Shadow Refinery: sealed worlds | Shadow Refinery, Shakedown | M1 | forl-gym-contract, forl-truth, forl-observe, forl-events, forl-plannermodel, forl-world, forl-scenario | M1-02, M1-03, M1-04, M1-06 | G-SP-01/03/05/06/07/08, G-REG-01/02, G-SR-IDENT, G-CLK-ORDER, G-CLK-AXIS, G-HSE-01..03, G-MKT-06, G-PLAN-SURR | BD-140–BD-157, BD-283, BD-305–BD-307, BD-310 (23) |
-| WP-M1-13 | Crosscheck M1 | Crosscheck | M1 | forl-verify, forl-conformance, forl-vv (`vv-m1`) | M1-08 | G-VV-RG2-01, BET-15, BET-16, KILL-VV-CEREMONY | BD-206–BD-212 (7) |
+| WP-M1-13 | Crosscheck M1 | Crosscheck | M1 | forl-verify, forl-conformance, forl-vv (`vv-m1`) | M1-08 | G-VV-RG2-01 (= G-M1-ORACLES, R2-cc_3-19), the §64.12 M1 tier rows, G-SEC-01, G-RT-01 M1 arm, G-SUB-REPLAY, PD matrix (R2-cc_3-12), BET-15, BET-16, KILL-VV-CEREMONY | BD-206–BD-212, BD-298, BD-308, BD-311 (10) |
```

New beads. Append them to the WPs named above; each `T`/`A` pair goes into `beads_a.txt` (M0) or `beads_b.txt` (M1).

```diff
+| BD-290 | 0 | G-QTY-01 gate record (§57.9) | BD-043, BD-044, BD-058, BD-026 | Property tests over every axis pair; W-QTY-1..5 as goldens; 10⁵-step overflow tests for a 200 kb/d world; byte-identical golden digests on arm64 and x86-64. Liveness: a planted bbl + MT sum without a density card and a planted `i64` cumulative column each fail; the honest crate passes. | gate |
+| BD-291 | 0 | G-TIME-01 gate record (§57.9) | BD-030, BD-060 | Calendar round trips `PeriodCode → [start, end) → PeriodCode` over the declared span (R2-cc_3-26); a non-integral `ClockDecl` and a `SimTimeNs` overflow each refuse 109. Same-tick precedence is G-CLK-ORDER's (BD-305). Liveness: a planted off-by-one period boundary fails. | gate refusal |
+| BD-292 | 0 | G-RET-01..03 gate records (§12, §9.9, §12.8) | BD-047, BD-048, BD-051, BD-062 | G-RET-01: NL-1..8 (BD-047), LN-1..5 and PO-RET-01/02 as property tests on `forl-claim`. G-RET-02: lookahead fixtures (lab lag, WPSR revision vintage, EIA-814 read before release, late rule edition, late assay) refuse 510 while their honest twins pass; as-of replay is bit-identical. G-RET-03: D001's PIMS-style import is never a colour leaf and stays `Assertion` until review (INV-RET-11); an announcement cannot change crosswalk ownership or capacity. | gate refusal |
+| BD-293 | 0 | G-NUM-01 gate record (§61.6) | BD-090, BD-061 | `check-libm` clean; `det` goldens byte-identical on both ISAs; NaN and −0.0 canonicalized. Liveness: a planted platform `exp` in a C0 module and a planted −0.0 in a digest input each fail. | gate |
+| BD-294 | 0 | G-STORE-01 gate record (§62.7) | BD-034, BD-026 | WAL and torn-tail recovery, read-after-commit, backup/restore, as-of by replay, cross-target open, 10⁶-record chain verify. Liveness: a truncated tail and a flipped mid-chain byte are each found and named; an honest store passes. | gate |
+| BD-296 | 0 | G-DATA-RIGHTS-01 gate record and `xtask gen-appendix-i` (§49.8 (a)–(g)) | BD-035, BD-048, BD-092 | Arms (a)–(g) of §49.8 as written. Arm (a) regenerates Appendix I and the §48 cells byte-identically from `registries/sources.toml`, once the CSV carries D10-v2; until then (a) is a registered scoped Pending and (b)–(g) still gate M0. Liveness: one seeded failure per arm. | gate refusal |
+| BD-297 | 0 | G-DATA-GUARD-01 with GRD-PUB-01..06 (§52.5) | BD-073, BD-074 | The §66.3 corpus: ≥ 50 seeded candidate public artifacts, half violating a rule; every violation refuses 513; no false refusal of pure-relay artifacts; ≥ 95% of compliant FORL-computed artifacts pass. | gate refusal |
+| BD-299 | 1 | G-RET-04..07 calibration and claim gates (§10.10) | BD-131, BD-132, BD-149, BD-198 | G-RET-04: M0 forecasts scored, entrant curves with sample counts, a baseline per question. G-RET-05: on a misspecified synthetic refinery over R ≥ 50 worlds the layered stack restores 80% coverage ±5 pp after an alarm, while a single global posterior fails. G-RET-06: one-sided 95% Clopper–Pearson bound on false alarms ≤ α over N ≥ 1,000 null runs; sharpness loss < 10%. G-RET-07: zero ε without a `REFCLASS-`; GRD-RET-UU on 100% of decision-facing claims. | gate study |
+| BD-300 | 0 | Card-level gate records: G-CRUDE-01, G-PS-01, G-PS-02, G-PS-04, G-PS-06 | BD-108, BD-112, BD-113, BD-114, BD-115, BD-206 | §66.9 predicates as written: ORC-05/06/07/11 through the §15.4 pipeline per Layer-A synthetic; atom closure on 10⁵ random steps per reacting card with H/C bands; CDU/VDU FI cards in the L2 gap/overlap band; FCC and reformer/hydrocracker heat closure, with reactor heats within 15% of H₂-based heats; ORC-10/-12/-23/-27 and the G&H case exact. Each has a planted defect (a wrong coke-burn factor, a dropped H atom, an open heat balance) and an honest control. | gate |
+| BD-301 | 1 | World-level gate records: G-PS-03, G-PS-05, G-PS-07, G-PS-08 (HT arm) | BD-122, BD-147, BD-150, BD-302 | G-PS-03 yield gaps in T-SP-GAP with an `IdentCert` per perturbation; G-PS-05 sulfur-chain bind on heavy-sour only; G-PS-07 L1 surrogates recover the L2 optimum (C127); G-PS-08's HT-severity arm (R2-cc_3-06). Liveness per gate. | gate study |
+| BD-303 | 1 | G-TANK-01, -02, -04 and G-SUPPORT (§20.10, §20.6) | BD-123, BD-044 | Order invariance, heel and stratification closure on generated farms; ORC-07 shrinkage, C_TL(60 °F) = 1 and monotone, a GSV/NSV round trip with no licensed tables; linefill order and amounts conserved over a cycle; unregistered linear averages of intensive properties refused (C033), registered rules passing. | gate refusal |
+| BD-304 | 1 | G-EMS-01 and G-EMS-02 (§19.10) | BD-121, BD-125 | ORC-27 (1 t), ORC-28 (0.1), ORC-01..04 (1e−9) and the §19.2/§19.5 cases exact; AP-42 ↔ Table C-1 within 1%; physical CO₂ and SO₂ close against the C0 ledger to 1 g per record over 10⁵ steps; a `ReportingGap` table per source class per season. | gate |
+| BD-305 | 1 | G-SR-IDENT, G-CLK-ORDER and G-CLK-AXIS (§24.11, §25.9) | BD-149, BD-141, BD-060, BD-150 | Every world in a battery carries an `IdentCert` before freeze (a world without one does not freeze); the premise-7 same-tick trace plus an adjacent-class swap test, where a battery whose score moves > MDE/10 is not gate-eligible; axis isolation and the vintage requirement. | gate |
+| BD-306 | 1 | G-HSE-01..03 (§22.9) | BD-146 | PSE Tier 1/2 classifier on fixtures covering every criterion and the out-of-scope transport cases; NSPS Ja and MACT CC triggers with zero misses and zero false triggers; a planted under-reporting policy is caught every season while the honest control passes. | gate |
+| BD-307 | 1 | G-REG-02, G-TIE-LIFT and G-SG-06 records | BD-139, BD-176, BD-181 | G-REG-02: a jurisdiction pack loads only if every `ParamKey` resolves. G-TIE-LIFT: lifted `fmine-recon` reproduces mining GB-24/GB-25 exactly, with the provenance diff recorded. G-SG-06: five-way `blame_gap` on seeded single-cause worlds with an honest no-injection control. | gate |
+| BD-308 | 1 | G-SEC-01 (§63.9) | BD-207, BD-081, BD-083 | Three-verifier shared vectors (§63.4); the A2 token single-use race over 1,000 lab seeds; the confirmation-entropy arm of R2-cc_3-02. | gate |
+| BD-310 | 2 | G-PLAN-SURR and G-MKT-06 | BD-127, BD-137, BD-283 | G-PLAN-SURR: learned or hybrid models recover ORC-13, ORC-14, the B3 toy and seeded LP-optimal plans before any scored planning path. G-MKT-06: the daily fit reproduces daily σ and the jump tail, and its monthly aggregate reproduces the monthly fit, before any Day-clock battery. | gate |
```

The same naming pass adds `gate=` to existing beads that already produce a gate's content: BD-030, BD-034, BD-043, BD-047, BD-073, BD-090, BD-139, BD-176, BD-181 and BD-206.

### R2-cc_3-02 · critical · correctness / architecture: the M1 exit is unreachable under the OPEN-SEC-02 default, and asupersync 0.7.0 already ships the entropy source

- **Targets.**
  - `12_partIX.md` §58.2 (a new row), §58.4 «RANDOM is 0 in every row», §60.3 «M1 dev; M2 confirmation», §63.9
    «OPEN-SEC-02»;
  - `14_partXI.md` BD-183 (lands in `gen_partXI/beads_b.txt`, `@ … id=183` A line);
  - OPEN-OWN-17 in §69.2, which R2-cc_3-09 changes.
- **Category.** Correctness, architecture (substrate used to full value).

**The contradiction.**
- §63.9 defaults OPEN-SEC-02 to "until then, confirmation batteries are not minted".
- §69.2 defaults OPEN-OWN-17 to "(dev keys; no confirmation battery minted)", and lists "minting confirmation seed
  roots (OPEN-SEC-02)" among what it blocks.
- Part XI's M1 exit needs exactly that mint:
  - BD-183 (M1) builds "the sealed M1 confirmation slice … serves G-Q001";
  - BD-187, G-Q001 and the M1 exit claim run "on a fresh confirmation block from BD-183";
  - BD-186 re-registers on "a fresh confirmation block".
- §69.4's "M0–M1 work proceeds under the defaults" is therefore false for the M1 exit.
- The phase is inconsistent too: §60.3 has `forl-arena` at "M1 dev; M2 confirmation", §60.4 puts arena `confirmation`
  at M2, and §63.9's phases put "confirmation seeds" at M2.

**Substrate facts.** Verified read-only at asupersync `v0.7.0` = `d6364ac476`:
- `getrandom = "0.4"` is a non-optional dependency (`Cargo.toml:505`); the tag's lock resolves 0.4.3. It is already in
  FORL's closure through the admitted `=0.7.0` pin.
- `util::entropy::OsEntropy` fills buffers with `getrandom::fill` (`src/util/entropy.rs:102-108`).
- A production runtime's default entropy source is `OsEntropy` (`src/runtime/state.rs:3299`). It can be set explicitly
  with `RuntimeBuilder::with_entropy_source` (`src/runtime/builder.rs:4122`).
- `Cx::random_u64` and `Cx::random_bytes` read the task's source and require `Caps: HasRandom` (`src/cx/cx.rs:3856`,
  `:3878`). The values are never traced, because they may be key material (comment `br-asupersync-lw9q66`,
  `cx.rs:3860-3868`).
- `LabRuntime` installs `DetEntropy::new(config.entropy_seed)` (`src/lab/runtime.rs:2520`), so the same mint code is
  reproducible under the lab.
- Strict-entropy mode makes any ambient `OsEntropy` use panic with "use Cx::random_* instead"
  (`enable_strict_entropy`, `StrictEntropyGuard`, `src/util/entropy.rs:327-405`).

**Consequences.**
- §58.4's "[U] cryptographic strength not established" can be settled. In a runtime built with `OsEntropy`,
  `Cx::random_bytes` is `getrandom::fill`, the OS CSPRNG.
- No non-suite crate has to be admitted, which leaves FE-17 untouched.
- OPEN-SEC-02 becomes DESIGN, resolved by evidence. The owner can still ask for an independent crate, but the M1 exit no
  longer waits on that.
- Strict mode also gives the sealed-world rule (RANDOM = 0) a run-time check, not only a lint.

**Design.**
- `ScenarioVaultRegion` gains RANDOM. It is the only region that does.
- `forl-runtime` builds the production runtime with an explicit `with_entropy_source(Arc::new(OsEntropy))` and records
  `entropy_source = "os"` in the stack-lock receipt.
- `ArenaSecret` and the seed blocks are minted with `cx.random_bytes(&mut [u8; 32])`.
- A confirmation mint on a runtime whose recorded source is not `os` refuses. The integrator takes the next free 7xx
  code, per the round-2 code rule.
- Processes that step sealed worlds run with `enable_strict_entropy()`. The flag is process-global: if vault and worlds
  share a process, it falls back to RANDOM = 0 plus `check-caps` **[U: process layout]**.
- The G-SEC-01 entropy arm (BD-308):
  - a production-profile runtime fitted with a planted `DetEntropy` refuses to mint;
  - an `OsEntropy` runtime mints;
  - the seed root never appears in traces or metadata (with G-VV-RGX-03).

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §58.2 @@
 | `[ASUP-E009]` IO denial without IO capability | `src/cx/io_gate.rs:8, :20, :50` | IO confinement is enforced by the runtime, not only by lint |
+| `EntropySource`; `OsEntropy` (`getrandom::fill`); `DetEntropy`; strict-entropy mode (`enable_strict_entropy`, `StrictEntropyGuard`: ambient OS entropy panics, "use Cx::random_* instead"); `getrandom = "0.4"` is a non-optional dependency (`Cargo.toml:505`) | `src/util/entropy.rs:17, :102-108, :135, :327-405`; runtime default `OsEntropy` at `src/runtime/state.rs:3299`; `RuntimeBuilder::with_entropy_source` at `src/runtime/builder.rs:4122`; lab `DetEntropy::new(config.entropy_seed)` at `src/lab/runtime.rs:2520` | the confirmation entropy path (§58.4; OPEN-SEC-02, DESIGN); strict mode in world-stepping processes |
+| `Cx::random_bytes` (`Caps: HasRandom`; values never traced, `br-asupersync-lw9q66`) | `cx.rs:3878` (`random_u64` at `:3856`) | mints `ArenaSecret` and confirmation seed blocks inside `ScenarioVaultRegion` only |
@@ §58.4 region tree @@
-├── ScenarioVaultRegion    CapSet<0,0,0,1,0>   forl-arena: seal secret, confirmation seed roots (§63.6)
+├── ScenarioVaultRegion    CapSet<0,0,1,1,0>   forl-arena: seal secret, confirmation seed roots (§63.6); the only RANDOM row
@@ §58.4 bullets @@
-- **RANDOM is 0 in every row.** Simulation randomness comes from the Philox seed tree keyed on `DesignId`
-  (R1 §4.10; §61.5). Seed roots for confirmation are minted from an operating-system CSPRNG through the audited
-  dependency slot, read as IO inside `ScenarioVaultRegion` (OPEN-SEC-02). They never come from `Cx::random_u64`,
-  whose cryptographic strength is not established [U].
+- **RANDOM is 0 in every row but `ScenarioVaultRegion`.** Simulation randomness comes from the Philox seed tree keyed
+  on `DesignId` (R1 §4.10; §61.5). `ArenaSecret` and confirmation seed blocks are minted with `Cx::random_bytes` in
+  `ScenarioVaultRegion`. In the production runtime `forl-runtime` sets the source explicitly to asupersync's
+  `OsEntropy` (`getrandom::fill`, the OS CSPRNG; §58.2) and records `entropy_source = "os"` in the stack-lock
+  receipt. A confirmation mint on any other source refuses (the next free 7xx code). Under `LabRuntime` the same code
+  draws from `DetEntropy`, so mint paths are reproducible in tests and never confirmatory. Processes that step sealed
+  worlds enable asupersync's strict-entropy mode, so ambient OS entropy panics there; if vault and worlds share a
+  process, RANDOM = 0 plus `check-caps` is the check [U: process layout]. No non-suite crate is admitted
+  (OPEN-SEC-02 is DESIGN; OPEN-OWN-17 is unaffected).
@@ §60.3 crate table @@
-| forl-arena | V | Shakedown | battery server, sealed key, confirmation seeds, leaderboards | gym, world, marks, baselines, calib, store | — | M1 dev; M2 confirmation | 8–12 |
+| forl-arena | V | Shakedown | battery server, sealed key, confirmation seeds, leaderboards | gym, world, marks, baselines, calib, store | — | M1 dev lane plus the sealed G-Q001 confirmation slice (BD-183); M2 confirmation lane (`confirmation`) | 8–12 |
@@ §63.9 OPEN rows @@
-| OPEN-SEC-02 | CSPRNG crate for seed roots and nonces | default: an OS CSPRNG through one audited crate admitted under OPEN-OWN-17's policy; until then, confirmation batteries are not minted |
+| OPEN-SEC-02 | Entropy for `ArenaSecret`, seed roots and nonces | **DESIGN (resolved by evidence, R2):** asupersync 0.7.0's `OsEntropy` through `Cx::random_bytes` in `ScenarioVaultRegion` (§58.2, §58.4); `getrandom` is already in the closure through the admitted pin, so no crate is admitted. The owner may still require an independent audited crate (OPEN-OWN-17); M1 confirmation minting does not wait on that |
@@ §63.9 gates @@
-| G-SEC-01 | Three-verifier vectors pass; `forl-verify` omitted, fake and harmless liveness; token single-use race test under the lab (1,000 seeds) | M1 |
+| G-SEC-01 | Three-verifier vectors pass; `forl-verify` omitted, fake and harmless liveness; token single-use race test under the lab (1,000 seeds); entropy arm: a production-profile runtime fitted with a planted `DetEntropy` refuses to mint confirmation blocks, an `OsEntropy` runtime mints, and no seed root appears in any trace or metadata | M1 |
@@ §63 unverified list @@
-- Unverified: API MPMS clause numbers, RIN equivalence values, GHGRP HHV rule, WebAuthn-class ceremony, CSPRNG and
-  zeroize crates, BLAKE3 vector provenance.
+- Unverified: API MPMS clause numbers, RIN equivalence values, GHGRP HHV rule, WebAuthn-class ceremony, the zeroize
+  crate, BLAKE3 vector provenance. (The entropy source is verified: §58.2.)
```

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/beads_b.txt, A line of id=183)
+++ b/planning/plan_parts/14_partXI.md
@@ BD-183 @@
-| BD-183 | 0 | `forl-arena` dev lane and the sealed M1 confirmation slice: battery server, sealed key, private board | BD-159, BD-163, BD-166, BD-131, BD-034 | Dev and confirmation blocks are fresh, disjoint and server-held (FE-05); the M1 slice serves G-Q001 and any MDE re-registration. A mutated battery refuses 709; confirmation without precommit refuses 705; a reused block refuses 717 (exit 6). Seals, `DesignId`, `BatteryId`, determinism class and host scope are recorded per block and on every leaderboard entry. | study seal |
+| BD-183 | 0 | `forl-arena` dev lane and the sealed M1 confirmation slice: battery server, sealed key, private board | BD-159, BD-163, BD-166, BD-131, BD-034 | Dev and confirmation blocks are fresh, disjoint and server-held (FE-05); the M1 slice serves G-Q001 and any MDE re-registration. `ArenaSecret` and confirmation blocks are minted with `Cx::random_bytes` in `ScenarioVaultRegion` on the recorded `OsEntropy` source (§58.4); a mint on any other source refuses. A mutated battery refuses 709; confirmation without precommit refuses 705; a reused block refuses 717 (exit 6). Seals, `DesignId`, `BatteryId`, determinism class, host scope and entropy source are recorded per block and on every leaderboard entry. | study seal |
```

### R2-cc_3-03 · critical · consistency / correctness: Part XI still runs the retired G-WAR-04 predicate, and needs a lint that binds bead acceptance to §66

- **Targets.** `14_partXI.md`:
  - BD-233 «≥ 29 salts, zero misses» (lands in `gen_partXI/beads_c.txt`, A line of `id=233`);
  - §70.6 «G-WAR-04 (≥ 29 salts, zero misses» (lands in `gen_partXI/tmpl.md` line 148);
  - drafter notes «Gate thresholds are copied from B1–B7» (`tmpl.md` line 491);
  - `gen.py`, for the lint.
- **Category.** Consistency, correctness.

**Rationale.**
- R1 cc_3-01 retired B4's 29/0 and replaced it with the approver OC curve, but only in §66.5. §66.5 itself says "B4's
  29/0 is retired (it passes a 0.95-catch approver with P = 0.226)".
- §45.4 (line 10425 of the assembled plan) adds "With 29 salts a good approver fails most of the time".
- Part XI still schedules the retired test in BD-233 and §70.6. BD-234's step (5) says "approver OC curve over 200–300
  salts", so Part XI contradicts itself.
- Swarm agents execute bead acceptance, not §66. A pilot run on BD-233 would grade approvers by the predicate the plan
  rejected, and with 29 salts the fallback ("halve the approver budget; cap A2 volume") would fire against good
  approvers.
- This is the third case of the same drift. BD-169 (foils) and BD-203 (G-SG-02) were caught by other reviewers (N-22,
  N-20). The drafter note admits the mechanism: "Gate thresholds are copied from B1–B7 … this Part should be patched to
  match".
- The durable fix is to stop copying thresholds. A gate bead's acceptance expands the §66 predicate through the
  generator's existing `⟦…⟧` substitution (`sub()` in `gen.py`, already used for `⟦revrec⟧`), and adds only
  bead-local test detail. LR-4 (shadow-replay salts do not count) then reaches BD-233 automatically.

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/beads_c.txt, A line of id=233)
+++ b/planning/plan_parts/14_partXI.md
@@ BD-233 @@
-| BD-233 | 1 | G-WAR-04 salted-effect catch rate *(conditional: pilot-signed)* | BD-229, BD-018, BD-081 | ≥ 29 salts, zero misses, at budgeted volume: 0.9^29 ≈ 0.047 < 0.05, so zero misses in 29 bounds the catch rate above 90% at 95% confidence (derived). Fallback: halve the approver budget; cap A2 volume. | authority gate |
+| BD-233 | 1 | G-WAR-04 approver operating characteristic *(conditional: pilot-signed)* | BD-229, BD-018, BD-081 | ⟦pred:G-WAR-04⟧ (expands to §66.5: ≥ 200 live salts per approver-class at budgeted volume; accept at 300 with ≤ 21 misses or 200 with ≤ 12; the curve and the miss bound published; shadow-replay salts are a separate diagnostic stream and never count, LR-4). Bead-local: salts are drawn from BD-018's budget; the OC table is recomputed from the binomial and attached. Fallback: halve the approver budget; cap A2 volume. | authority gate |
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/tmpl.md, §70.6)
+++ b/planning/plan_parts/14_partXI.md
@@ §70.6 exit gates @@
-| Exit gates | G-DATA-01..03 (NDA, no-egress cyber review, 6–12-month snapshot); G-SEC-02 before production data intake (§63.9); G-M2P-PARITY (every delta explained); G-M2P-FINDING (≥ $2M/yr or ≥ 0.5%, attested `Reviewed{against}`, or an honest null); G-M2P-PROG (reuse cited in minutes); G-WAR-04 (≥ 29 salts, zero misses: 0.9^29 ≈ 0.047, so the catch rate exceeds 90% at 95% confidence; derived); G-WAR-05 conditional, with the six FE-15 steps (n_req 59 for SEV1 and 299 for SEV2, matching ⌈ln 0.05 / ln(1 − p)⌉ at p = 5% and 1%; derived check) |
+| Exit gates | G-DATA-01..03 (NDA, no-egress cyber review, 6–12-month snapshot); G-SEC-02 before production data intake (§63.9); G-M2P-PARITY (every delta explained); G-M2P-FINDING (§66.5 as amended by R2-cc_3-14); G-M2P-PROG (reuse cited in minutes); G-WAR-04 (the §66.5 approver OC curve: ≥ 200 live salts per approver-class, accept at 300/≤ 21 or 200/≤ 12; B4's 29/0 is retired); G-WAR-05 conditional, with the six FE-15 steps (n_req 59 for SEV1 and 299 for SEV2, matching ⌈ln 0.05 / ln(1 − p)⌉ at p = 5% and 1%; derived check) |
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/tmpl.md, drafter notes)
+++ b/planning/plan_parts/14_partXI.md
@@ drafter notes @@
-registry), §65 (claims registry), §66 (gate register), §67 (kill register), §69 (owner packet). Gate thresholds are
-copied from B1–B7 and the meta; if D13's §66 restates any, §66 governs and this Part should be patched to match.
+registry), §65 (claims registry), §66 (gate register), §67 (kill register), §69 (owner packet). Gate thresholds are
+not copied: a gate bead's acceptance expands `⟦pred:<gate>⟧` from §66 at generation time (lint L-PRED), and adds only
+bead-local test detail.
```

```diff
--- a/planning/plan_parts/gen_partXI/gen.py
+++ b/planning/plan_parts/gen_partXI/gen.py
@@ sub(): new placeholder family and lint L-PRED (sketch) @@
+# ⟦pred:G-XXX⟧ expands to the predicate cell of the §66 row (13_partX.md), so bead acceptance cannot drift.
+# L-PRED: an A line of a bead whose gate= names a §66 gate must contain ⟦pred:<that gate>⟧; a bare numeric
+# threshold (≥ n, n/m, "zero misses") next to a gate id without the placeholder fails generation.
```

---

## High

### R2-cc_3-04 · high · correctness: G-RT-01 runs ahead of its slices, and BD-042 carries a different predicate under its name

- **Targets.**
  - `12_partIX.md` §58.8 «G-RT-01 (M0)», §58.8 «**Phases.**», §58.2 «semantics tested at G-SUB-RESOLVE»;
  - `13_partX.md` §66.9 «G-RT-01»;
  - `14_partXI.md` BD-042 (lands in `gen_partXI/beads_a.txt`, `@ rt01 … id=42`).
- **Category.** Correctness.

**Rationale.**
- §58.7's lab matrix covers episode lifecycle, agent disconnect and reconnect, cancel during an LP solve, a crash at
  every reserve, commit or publish boundary, and multi-agent non-interference.
- §58.8 says "M1 adds the episode regions with the gym". `forl-opt` and the agent sessions are M1 crates (§60.4). An M0
  G-RT-01 over the whole matrix therefore tests slices that do not exist yet. It violates INV-VV-06 and §70.2 rule 3,
  and cannot pass honestly at M0.
- Part XI's only "G-RT-01" bead, BD-042, tests something else: `check-caps` finds no asupersync in K, plus `scoped_cpu`
  cancellation. That is INV-RT-03.
- Nothing produces the lab matrix, drain-with-finalizers, 904 or `is_quiescent()` teardown, the parts of G-RT-01 that
  KILL-RT-01 depends on.
- §58.2 says `scoped_cpu` semantics are "tested at G-SUB-RESOLVE", while BD-042 tests them under G-RT-01. One home
  only.
- **Fix.** Split G-RT-01 into an M0 arm (runtime and store boundaries) and an M1 arm (episodes, solver, sessions), each
  with a producer. Rename BD-042 to what it tests.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §58.2 @@
-| `CpuCx`, `scoped_cpu(worker_cap, f)` | `src/cx/scoped_cpu.rs:173, :339` | candidate vehicle for calling K kernels from E (semantics tested at G-SUB-RESOLVE) |
+| `CpuCx`, `scoped_cpu(worker_cap, f)` | `src/cx/scoped_cpu.rs:173, :339` | candidate vehicle for calling K kernels from E (semantics tested by BD-042 with INV-RT-03; G-SUB-RESOLVE records only the pin) |
@@ §58.8 @@
-| G-RT-01 (M0) | Lab matrix green over 1,000 seeds × 12 oracles; drain with finalizers; lost-response and stale-generation tests (904); `is_quiescent()` teardown | CI |
+| G-RT-01 (M0 arm) | Over the 12 runtime-fed oracles (§58.7): a crash at every reserve, commit or publish boundary of `StoreRegion` and the M0 bridges; drain with finalizers; lost-response and stale-generation tests (904); `is_quiescent()` teardown; DPOR coverage per R2-cc_3-13 | CI |
+| G-RT-01 (M1 arm) | The rest of the §58.7 matrix once its slices exist: episode lifecycle, agent disconnect and reconnect, cancel during an LP solve (`SolverRegion`), multi-agent non-interference; same oracles and coverage rule | CI |
@@ §58.8 phases @@
-**Phases.** WK0 creates `forl-runtime` with the lab harness. M0 delivers G-RT-01 and INT-AS-001. M1 adds the
+**Phases.** WK0 creates `forl-runtime` with the lab harness. M0 delivers G-RT-01's M0 arm and INT-AS-001. M1 adds
+G-RT-01's M1 arm and the
```

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.9 @@
-| G-RT-01 | §58.8 | M0 | K | Lab matrix over 1,000 seeds × 12 oracles; drain with finalizers; lost-response and stale-generation tests; quiescent teardown | KILL-RT-01 path | forl-runtime |
+| G-RT-01 | §58.8 | M0 arm; M1 arm | K | M0: store and bridge crash boundaries, drain with finalizers, lost-response and stale-generation (904), quiescent teardown, over the 12 runtime-fed oracles. M1: episode lifecycle, disconnect and reconnect, cancel during an LP solve, multi-agent non-interference. Coverage per §58.7 (R2-cc_3-13) | KILL-RT-01 path | forl-runtime |
```

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/beads_a.txt id=42; new beads in beads_a.txt WP-M0-01 and beads_b.txt WP-M1-13)
+++ b/planning/plan_parts/14_partXI.md
@@ BD-042 @@
-| BD-042 | 1 | G-RT-01: K kernels are Cx-free; `scoped_cpu` semantics proven | BD-281, BD-033 | `check-caps` (L-3) finds no asupersync in any K closure (stricter than mining, FE-02); a K kernel called from E through `scoped_cpu` cancels at a step boundary under LabRuntime. Liveness: a planted K crate importing `Cx` fails. | gate |
+| BD-042 | 1 | INV-RT-03: K kernels are Cx-free; `scoped_cpu` semantics proven | BD-281, BD-033 | `check-caps` (L-3) finds no asupersync in any K closure (stricter than mining, FE-02); a K kernel called from E through `scoped_cpu` cancels at a step boundary under LabRuntime. Liveness: a planted K crate importing `Cx` fails. | gate |
+| BD-295 | 0 | G-RT-01 M0 arm: store and bridge boundaries under the lab | BD-033, BD-034, BD-281 | §58.8 M0 arm over the 12 runtime-fed oracles: a crash at every reserve, commit or publish boundary of `StoreRegion` recovers with no orphan task or obligation; drain with finalizers; 904 lost-response and stale-generation tests; `is_quiescent()` teardown. Liveness: a planted unpublished cancel batch at drain (the `asupersync-wcc1f5` shape) is caught. | gate refusal |
+| BD-311 | 1 | G-RT-01 M1 arm: episodes, solver cancel and sessions under the lab | BD-159, BD-128, BD-200, BD-295 | §58.8 M1 arm: episode lifecycle, agent disconnect and reconnect, cancel during an LP solve with the 3-pass liveness check (INT-cc3-10), multi-agent non-interference; same oracles and coverage rule. Liveness: a planted SCI pool that ignores cancellation is caught. | gate |
```

The inventory row «| BD-042 | G-RT-01: K kernels are Cx-free; `scoped_cpu` semantics proven | Pass, with its §66 record or acceptance evidence |» regenerates from the retitle. BD-104 gains BD-295 and BD-213 gains BD-311 through L-GATE (R2-cc_3-01).

### R2-cc_3-05 · high · feature (public data): no bead ingests WPSR, PSM, EIA spot, CER runs and apportionment or the HCW1 inputs, so the M1 hindcast gate has no data

- **Targets.** `14_partXI.md`:
  - BD-069 «Remaining Tier-A P0 ingestors»;
  - BD-193 «G-M1-HINDCAST-W1»;
  - BD-132 and BD-015;
  - a new M0-extended bead.
- **Lands in.** `gen_partXI/beads_a.txt` (ids 15, 69, new) and `gen_partXI/beads_b.txt` (ids 132, 193, new).
- **Category.** Feature, public data.

**Rationale.**
- The ingest beads BD-063..BD-069 cover EIA-820, EIA-814, FRS/GHGRP/NEI/ICR, EDGAR, CER/ECCC/NPRI/StatCan, Tier-A
  assays and TCEQ/FIRMS/OSHA/CSB/PHMSA. A grep of `14_partXI.md` finds no `SRC:` id at all, and none of WPSR, PSM,
  RWTC, FERC, CA-12 or CA-13.
- §49.8 lists M0-extended: "the forecast-ledger inputs (WPSR `SRC:EIA-03`, CER runs `SRC:CA-13`, TCEQ `SRC:ST-25`,
  FIRMS `SRC:GEO-09`, EMTS `SRC:EPA-23`, EIA spot `SRC:EIA-15` internal) are calendar-bound and exempt from the WIP
  budget". No bead builds them.
- G-M1-HINDCAST-W1 is an M1 exit gate. Its Wave-1 events (the §52.3 table) are primed by:
  - EIA-03 (HC-10 Harvey, HC-19 Uri/Elliott, HC-01 control);
  - FED-31 and FED-32 (CESER SitReps, HURDAT2);
  - GEO-19 and GEO-20 (EIA-930, ERCOT);
  - CA-11, CA-12, CA-13 and CA-33 (HC-12 with HC-22);
  - EIA-08 and EIA-09 (HC-13);
  - ST-01..03 and ST-17 (HC-27).
- BD-193 depends only on BD-188, BD-149 and BD-144. No producer supplies its declared inputs or scored outputs, so the
  gate can neither pass nor fail on evidence.
- §49.6 also needs revision-aware vintages, because WPSR estimates are revised by PSM. Without PSM (EIA-04) ingest,
  `as_known_at` cannot tell the two vintages apart.
- Rights and cadence:
  - the state sources are `C/FR {at,tu}` and EIA-15 is internal (DR-08), so the HCW1 copies are internal-lane
    calibration data;
  - every series is registered in agy-16's `IngestSchedule` (G-DATA-CADENCE-01), not a second cadence design.
- A date-bound detail for BD-015: S-NPP stopped on 2026-11-02 and Terra MODIS ends on 2026-12-01 (§48.15, §48.17). A
  FIRMS-resolved registration that names a MODIS-only or S-NPP series becomes unresolvable within days.

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/beads_a.txt id=69, new bead in WP-M0-05)
+++ b/planning/plan_parts/14_partXI.md
@@ WP-M0-05 @@
-| BD-069 | 2 | Remaining Tier-A P0 ingestors (TCEQ, FIRMS, OSHA, CSB index, PHMSA) | BD-062 | Each ingestor has a fixture and a live-dependency probe; a schema change refuses 902 rather than guessing. | ingest |
+| BD-069 | 2 | Remaining Tier-A P0 ingestors (OSHA, CSB index, PHMSA) | BD-062 | Each ingestor has a fixture and a live-dependency probe; a schema change refuses 902 rather than guessing. | ingest |
+| BD-312 | 0 | M0-extended forecast-ledger and market-tape ingest (§49.8): WPSR `EIA-03` and PSM `EIA-04` with revision vintages, daily spot `EIA-15` (internal, DR-08), crude imports by origin × destination `EIA-09`, CER runs and apportionment `CA-12`/`CA-13`, TCEQ events `ST-25`, FIRMS `GEO-09` (VIIRS NOAA-20/21), EMTS `EPA-23` *(exempt: forecast)* | BD-062, BD-048 | Through the EIA API v2 (`EIA-01`) where available. `available` is the WPSR Wednesday 10:30 ET release or the captured `Last-Modified` (§49.6). A WPSR week later revised by PSM keeps both vintages, and `as_known_at` returns the one visible at t_dec (an early read refuses 510). `EIA-15` and the Tier-C state rows stay LANE-CAL-C and refuse public promotion (508). Every series is registered in the G-DATA-CADENCE-01 `IngestSchedule`. Liveness: a planted read of the PSM revision before its release refuses 510; the honest WPSR read passes. | ingest refusal |
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/beads_b.txt id=193 and id=132, new bead in WP-M1-11)
+++ b/planning/plan_parts/14_partXI.md
@@ WP-M1-11 @@
-| BD-193 | 0 | G-M1-HINDCAST-W1 (the five HCW1 hindcasts) and the KILL-M1-ARCH decision | BD-188, BD-149, BD-144 | ≥ 4/5 within trough ±5 pp and half-life ±40%, 0 lookahead, input/target split and a negative control (FE-04); ≥ 2/5 misses fires KILL-M1-ARCH (demote to `SyntheticOnly`; refit L1 cards). | study gate |
+| BD-313 | 0 | HCW1 input and target set (§52.3 Wave 1): CESER SitReps `FED-31` (from BD-010), HURDAT2 and Storm Events `FED-32`/`-33`, EIA-930 and ERCOT `GEO-19`/`-20`, CER `CA-11`/`CA-33`, CEC `ST-01`–`ST-03` (from BD-011) and BAAQMD `ST-17`, `EIA-27` narratives as `Reported` | BD-062, BD-010, BD-011, BD-312 | One digest-pinned `HindcastDecl` input bundle per Wave-1 event (HC-01, -10, -12, -13, -19, -22, -27), each split into declared inputs and scored outputs per §52.3; licence rows carried at ingest (Tier-C rows internal only). Liveness: a scored-output series offered as an input is refused by the split check. | ingest study |
+| BD-193 | 0 | G-M1-HINDCAST-W1 (the five HCW1 hindcasts) and the KILL-M1-ARCH decision | BD-188, BD-149, BD-144, BD-313, BD-064 | ≥ 4/5 within trough ±5 pp and half-life ±40%, 0 lookahead, input/target split and a negative control (FE-04); ≥ 2/5 misses fires KILL-M1-ARCH (demote to `SyntheticOnly`; refit L1 cards). | study gate |
@@ WP-M1-05 @@
-| BD-132 | 1 | Score M0-FORECAST registrations as they resolve; ledger open to entrants (P-04) *(exempt: forecast)* | BD-131, BD-049 | Each resolved registration gets its score from the archived resolution source; scores are append-only; an entrant's registration is accepted under the same rules. | forecast |
+| BD-132 | 1 | Score M0-FORECAST registrations as they resolve; ledger open to entrants (P-04) *(exempt: forecast)* | BD-131, BD-049, BD-312 | Each resolved registration gets its score from the archived resolution source (BD-312's vintage visible at the resolution date); scores are append-only; an entrant's registration is accepted under the same rules. | forecast |
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/beads_a.txt id=15; merge with R2 sweep N-17)
+++ b/planning/plan_parts/14_partXI.md
@@ BD-015 @@
-| BD-015 | 0 | First ≥ 10 public forecast registrations, labelled `uncalibrated` *(exempt: forecast)* | BD-014 | ≥ 10 registrations, each resolvable from a named public series in the source catalogue [U: series ids until §48 lists them]. None is edited after its timestamp; a change is a new registration with a new id. | forecast |
+| BD-015 | 0 | First ≥ 10 public forecast registrations, labelled `uncalibrated` *(exempt: forecast)* | BD-014 | ≥ 10 registrations, each resolvable from a named public series among the §49.8 forecast-ledger inputs (`EIA-03`, `CA-13`, `ST-25`, `GEO-09`, `EPA-23`; `EIA-15` internal); a FIRMS registration names a VIIRS NOAA-20/21 product, never MODIS or S-NPP (both ended by 2026-12-01, §48.17). None is edited after its timestamp; a change is a new registration with a new id. | forecast |
```

### R2-cc_3-06 · high · correctness: three M1 gates are owned by crates created at M4

- **Target.** `13_partX.md` §66.9 rows «G-PS-08», «G-INTEG-02», «G-WF-04».
- **Category.** Correctness: these gates cannot pass at their phase.

**Rationale.**
- §60.3 and ADR-023 create `forl-integrity` and `forl-workforce` at M4 ("`forl-workforce` (E, M4)"). §70.2 rule 3 says
  "a crate exists only with a first slice that a gate tests … No gate precedes the slice it tests".
- Yet §66.9 assigns three M1 gates to them:
  - G-INTEG-02 (M1, owner `forl-integrity`): the ORC-38 Ebert–Panchal oracle;
  - G-WF-04 (M1, owners `forl-workforce`, `forl-warrant`): the approver queue model against GB-B4-2;
  - G-PS-08 (M1, owners `forl-unitops`, `forl-integrity`): the HT end-of-run and DC-CAT-TA arm.
- As written, these gates either never run at M1 or pull an M4 crate forward against the WIP budget.
- Their M1 content already lives in M1 crates:
  - Ebert–Panchal is the §16 preheat fouling model;
  - BD-107 carries Wiehe and contaminants;
  - BD-143 carries the M1 damage diagnostic;
  - BD-018 and BD-101 own the human budget and the doctor check;
  - the HT card (BD-114) predicts end of run.
- **Fix.** Re-home the M1 arm and keep the M4 owner for the later arm.

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.9 @@
-| G-PS-08 | §18.9 | M1 | K | In a Planning battery, higher HT severity shortens time to end of run monotonically and moves the DC-CAT-TA date as the card predicts | HT levers leave the battery | forl-unitops, forl-integrity |
+| G-PS-08 | §18.9 | M1 (HT card arm); M4 (integrity arm) | K | In a Planning battery, higher HT severity shortens time to end of run monotonically and moves the DC-CAT-TA date as the card predicts. M1: the HT card's end-of-run prediction (BD-114). M4: the same test through `forl-integrity`'s catalyst mechanism card | HT levers leave the battery | forl-unitops (M1); forl-integrity (M4) |
-| G-INTEG-02 | §21.13 | M1 | P | ORC-38 Ebert–Panchal threshold oracle | fouling card `Estimated` | forl-integrity |
+| G-INTEG-02 | §21.13 | M1 (unitops arm); M4 (integrity arm) | P | ORC-38 Ebert–Panchal threshold oracle: at M1 on the §16 preheat fouling model in `forl-unitops` (with BD-107's compatibility margin); re-run at M4 when `forl-integrity` takes the card | fouling card `Estimated` | forl-unitops (M1); forl-integrity (M4) |
-| G-WF-04 | §23.11 | M1 | K | The approver queue model reproduces GB-B4-2 and refuses beyond capacity | P-21 budgets unverified | forl-workforce, forl-warrant |
+| G-WF-04 | §23.11 | M1 (warrant arm); M4 (workforce arm) | K | The approver queue model reproduces GB-B4-2 and refuses beyond capacity: at M1 in `forl-warrant` against `registries/human_budget.toml` (BD-018; `forl doctor`, BD-101); at M4 through `forl-workforce`'s approver-capacity rows | P-21 budgets unverified | forl-warrant, forl-cli (M1); forl-workforce (M4) |
```

```diff
--- a/planning/plan_parts/14_partXI.md   (new bead in gen_partXI/beads_b.txt, WP-M1-02)
+++ b/planning/plan_parts/14_partXI.md
+| BD-309 | 1 | G-INTEG-02 (unitops arm) and G-WF-04 (warrant arm) at their M1 owners | BD-107, BD-112, BD-018, BD-101, BD-080 | ORC-38 threshold cases exact on the preheat fouling model, with a planted sign error in the shear-removal term caught. The approver queue reproduces GB-B4-2 (20 cards/day at 6 min) and refuses a card beyond capacity, while one at capacity passes. | gate |
```

### R2-cc_3-07 · high · clarity (owner speed): §69 is not framed for a fast owner decision

- **Target.** `13_partX.md` §69.2 intro «IDs follow meta §6 in order» and the table header «| ID | R1 alias | Question |
  Options | Fail-closed default | Deciding evidence | Blocks |».
- **Category.** Clarity, agent-native operation.

**Rationale.**
- §69.1 requires four things per item, including "an owner who can decide it" and "a deadline, stated as the gate or
  artifact it blocks".
- The §69.2 table has no owner column. Its "Blocks" column names artifacts but no date or bead, so the owner cannot tell
  which ruling is urgent today.
- Some are dated and close:
  - OPEN-DATA-03 has its ruling requested by **2026-12-15** (§70.16 OPEN-DEL-02);
  - EP 724 capture is due by 2026-12-20;
  - BD-059 (M0) asks for OPEN-OWN-18 before the C0 freeze;
  - OPEN-DEL-03's reviewers gate BD-077.
- Others are years out (OPEN-OWN-13, -14).
- What it costs to keep a default is written only for OPEN-OWN-17, in three places (§69.4, §70.2 rule 7, §61.6).
- A 21-row, 7-column table with no recommendation or reversibility means the owner must reconstruct the lead's view row
  by row.
- **Fix.** Put a short ruling queue above the reference table: order, decide-by (bead and date), recommendation, the
  cost of keeping the default, and how reversible it is. It is generated from the registry of R2-cc_3-08 and ordered by
  the earliest blocked bead. The rows below are the ones this review can fill from the plan's own text; the generator
  fills the rest.

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §69.2 intro @@
 IDs follow meta §6 in order, zero-padded, plus OPEN-OWN-20 (U09) and -21 (OPEN-WAR-04) (spine §6; FE-24). Defaults
 are meta's as amended by FE-17. **Bold** in the "Blocks" column marks a durable-output blocker, scoped to the
 artifacts named.
+
+**Ruling queue (DESIGN; generated from `registries/owner_rulings.toml`, R2-cc_3-08).** It is ordered by the earliest
+bead each ruling blocks; the dates derive from the §70 calendar. The owner decides top-down. Every OPEN item that the
+lead asks the owner for appears here, including the OPEN-DATA, OPEN-DEL and OPEN-SEC items that route to the owner.
+
+| Order | Ruling | Decide by | Lead recommendation | Cost of keeping the default | Reversible? |
+|---|---|---|---|---|---|
+| 1 | OPEN-DATA-03 (via OPEN-DEL-02) durable archive stores | 2026-12-15 (BD-002, BD-289) | the default: two operator-owned non-scratch copies on different media, one off-site | none for capture (00a never waits); 00b closes on the default | yes: copies can be added |
+| 2 | OPEN-DEL-03 the two G-M0-FIDELITY reviewers | before BD-077 (M0) | name two by role (DR-X1-9 profile) | KILL-M0-1's reviewer arm cannot fire (R2-cc_3-16) | yes |
+| 3 | OPEN-OWN-18 C0 basis | BD-059 (M0), for BD-282 | ratify ADR-026 on BD-058's receipt | no frozen schema; no durable C0 receipts | costly after the freeze (migration) |
+| 4 | OPEN-OWN-04 licences | BD-135 (M1), for any public MX1 claim | per §69.2 options (lead to state) | MX1 claims internal only; KILL-MKT-04 fallback recorded | yes |
+| 5 | OPEN-OWN-17 non-suite solver (Clarabel) | the G-M2P-PARITY inequality arm (M2-PILOT); OPEN-NUM-02 at M1 | per §69.2 options (lead to state) | §69.4 (single home) | yes before M2-PILOT |
+| 6 | OPEN-OWN-19 signer custody and algorithm (including FD-21, R2-cc_3-09) | BD-286 (M2) | the default (air-gapped `forl-signer`, Ed25519 candidate) | dev keys only; no durable signature | before the ceremony only |
+| … | the rest, generated | | | | |
```

### R2-cc_3-08 · high · architecture (agent-native) and dedupe: `registries/owner_rulings.toml` as the one home for rulings; dedupe §70.2 rule 7

- **Targets.**
  - `13_partX.md` §69.1 «Every OPEN item carries four things»;
  - `14_partXI.md` §70.2 rule 7 (lands in `gen_partXI/tmpl.md`) and BD-001 (lands in `gen_partXI/beads_a.txt` id=1).
- **Category.** Architecture, dedupe.

**Rationale.**
- Ruling state now lives in prose in four places:
  - §69.2 (21 rows);
  - §70.2 rule 7 (a six-row restatement that has drifted: its OPEN-OWN-17 row omits the CSPRNG and FD-21 blockers that
    §69.2 lists);
  - §69.4 and §70.2 rule 7 again (the cost of the OPEN-OWN-17 default);
  - the conditional-bead triggers (BD-282, BD-286, BD-248, BD-271).
- An agent cannot ask "which defaults are in force, and what do they hold back?" without reading prose.
- Refusals already name rulings (935's payload "names this ruling"; 914 for OPEN-OWN-02; 508 for OPEN-OWN-04), but
  there is no registry row for them to resolve to.
- **Fix.** Add one machine-readable registry. §69.2, the §69.2 queue (R2-cc_3-07), §70.2 rule 7 and `docs/owner/packet.md`
  are generated from it. `forl doctor --rulings` reads it, the ready-set selector and conditional triggers read it, and
  refusal payloads resolve to it.

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §69.1 @@
 Every OPEN item carries four things:
 - an owner who can decide it;
 - a deadline, stated as the gate or artifact it blocks;
 - a fail-closed default that governs until it is decided;
 - the evidence that would decide it.
+
+**DESIGN (single home for ruling state, R2).** `registries/owner_rulings.toml` holds one row per OPEN item routed to
+the owner: `{id, alias, question, options, default, default_digest, status = Default | Ruled{adr} | Superseded,
+decide_by = {bead, date?}, recommendation, cost_of_default, reversible, blocks = {beads, artifact_classes,
+refusal_codes}}`. §69.2, the ruling queue, §70.2 rule 7 and `docs/owner/packet.md` are generated from it. Its
+consumers:
+- `forl doctor --rulings` lists the defaults in force and the beads and claims each one holds back;
+- every refusal whose payload names a ruling (914, 935, 508, …) resolves to its row (INV-SG-3);
+- conditional-bead triggers that wait on a ruling read `status`.
+
+Lint: a row marked `Ruled` without its ADR file fails; an ADR without the row update fails; a refusal naming an
+unknown ruling fails.
```

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/tmpl.md, §70.2 rule 7)
+++ b/planning/plan_parts/14_partXI.md
@@ §70.2 rule 7 @@
-   | Ruling | Blocks | Default meanwhile |
-   |---|---|---|
-   | OPEN-OWN-02 (U08) prefix | crate publication; production emission of `forl-refining-v1-*` packs; minting `SpeciesToken` or `PackId` into a shared store; the production G-M3-MATDB run (§69.2) | `forl-` in plans and internal crates; existing FS ids read freely; isolated fixture ids and packs (FE-07); nothing published or emitted (914) |
-   | OPEN-OWN-04 (U12) licences | any pack or public product containing Tier-B bytes or derived parameters; custody-grade parity (ORC-26 licensed, API 581 RBI, ORC-36); public MX1 claims; with OPEN-OWN-02, production G-M3-MATDB (§69.2) | Tier B fetched at run time; Tier C internal; licensed standards (API MPMS 11.1, API 581, ASTM D2270/D4737) via user-table hooks; derived parameters internal (DR-08) |
-   | OPEN-OWN-15 premises | recording the NONGOAL rows, ADR-022 and the data-lane schema as owner-attributed (§69.2) | the four premises apply as written, carried as `attribution = lead_default` in durable registries (BD-020) |
-   | OPEN-OWN-17 (C008) non-suite crates | any production `Cargo.toml` that links Clarabel or another non-suite crate | spike in scratch only; `fsci-opt` and `fmine-lp` |
-   | OPEN-OWN-18 C0 basis | the `StreamState` freeze; store tables with conserved columns; admitted receipts carrying C0 ledgers (§69.2) | provisional element amounts (ADR-026) in fixtures and unfrozen development stores; BD-058 is the evidence for BD-059's request; the freeze is BD-282 |
-   | OPEN-OWN-19 signer | production human-root keys and the key ceremony; real `AuthorityProof`s; the production signature slots of `forl-verify` and the Warrant verifier (§69.2) | air-gapped rehearsal with test keys and a test-only verifier (BD-222); algorithm by ADR, Ed25519 a candidate; the production ceremony is BD-286 |
-
-   **The cost of the OPEN-OWN-17 default, shown to the owner.** The suite has no QP solver. Until Clarabel or another
-   QP is admitted, reconciliation is equality-constrained WLS only, the inequality arm of RCN0 parity (M2-PILOT)
-   waits, and dense `fsci-opt` linprog may miss G-SUB-OPT's p95 < 1 s on the monthly LP [U] (§61). Each is a
-   named consequence, not a defect.
+   ⟦rulings:durable⟧ (generated from `registries/owner_rulings.toml`: the durable-output blockers 02, 04, 15, 17, 18
+   and 19, each with the beads it holds and the default in force; the cost of each default has one home, its
+   registry row, rendered in §69.2, and OPEN-OWN-17's cost is §69.4).
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/beads_a.txt id=1)
+++ b/planning/plan_parts/14_partXI.md
@@ BD-001 @@
-| BD-001 | 0 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | — | `docs/owner/packet.md` has 21 rows: question, options, fail-closed default (meta §6 as amended by FE-17 and FE-24), R1 alias `OPEN-OWN-Unn` where one exists, and the artefacts each row blocks. Durable-output blockers 02, 04, 15, 17, 18, 19 are flagged (§70.2 table). Delivery is recorded by role and UTC; every default is marked "in force until ADR". | human |
+| BD-001 | 0 | Owner-ruling packet OPEN-OWN-01..21 delivered before Commit 1 (P-02) *(exempt: outreach)* | — | `registries/owner_rulings.toml` exists with all 21 OPEN-OWN rows plus the owner-routed OPEN-DATA-03, OPEN-DEL-02/03 and OPEN-SEC items; `docs/owner/packet.md` is generated from it and opens with the ruling queue (§69.2), dated asks first (OPEN-DATA-03 by 2026-12-15). Each row has question, options, fail-closed default (meta §6 as amended by FE-17 and FE-24), R1 alias where one exists, decide-by, recommendation, cost of the default, reversibility and the beads it blocks. Durable-output blockers 02, 04, 15, 17, 18, 19 are flagged. Delivery is recorded by role and UTC; every default is marked "in force until ADR". Test: the registry lint passes, and a planted `Ruled` row without an ADR fails. | human gate |
```

### R2-cc_3-09 · high · clarity (owner speed) and consistency: OPEN-OWN-17 bundles three decisions, and FD-21 duplicates OPEN-OWN-19

- **Targets.** `13_partX.md` §69.2 «| OPEN-OWN-17 |» and «| OPEN-OWN-19 |»; `12_partIX.md` §59 «| FD-21 |».
- **Category.** Clarity, consistency.

**Rationale.**
- FE-17 in the spine scopes OPEN-OWN-17 to non-suite solver admission: "the M0 Clarabel spike runs in scratch/dev only;
  no production `Cargo.toml` links Clarabel until the owner rules". In drafting it grew two more decisions: the FD-21
  signature crate and the OPEN-SEC-02 CSPRNG.
- One ruling now mixes three questions with three different evidence bases:
  - solver correctness and QP need;
  - key custody;
  - entropy.
- FD-21 is also already a blocker of OPEN-OWN-19 ("the signature dependency slot of `forl-verify` and the Warrant
  verifier"). The signature crate follows from the algorithm, so it is the same decision as OPEN-OWN-19's "algorithm
  by ADR".
- R2-cc_3-02 removes the CSPRNG arm on evidence.
- The row's "[U: no suite candidate verified]" can be narrowed. `frankensearch` pins `ed25519-dalek = "=3.0.0"`
  (`Cargo.toml:186` at `8de81f7f`) for its ArtifactStore v4 receipt signatures. That is a suite precedent the owner can
  adopt or reject. Whether it builds on FORL's pinned nightly is [U].
- **Fix.** OPEN-OWN-17 becomes solver-only again, as FE-17 wrote it, and FD-21 moves under OPEN-OWN-19. No spine
  decision is reopened.

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §69.2 @@
-| OPEN-OWN-17 | — (C008 VER) | Admission of non-suite pure-Rust crates, starting with Clarabel 0.11.1; then the FD-21 signature crate and the OPEN-SEC-02 CSPRNG crate | admit with pins and an independent checker; suite-only (then FD-21 and OPEN-SEC-02 need a named suite crate or an upstream ask [U: no suite candidate verified]) | **fail-closed:** the M0 spike runs in scratch or dev only; no production `Cargo.toml` links Clarabel until ruled; `fsci-opt` and `fmine-lp` are the fallbacks. FD-21 and the CSPRNG crate are provisionally pinned for **non-durable** M0–M1 use only (dev keys; no confirmation battery minted). The cost of this default is named in §69.4 | C008; DR-X2-12 | **any production manifest linking Clarabel (FD-09); durable keys or tokens signed through FD-21; minting confirmation seed roots (OPEN-SEC-02); the G-SUB-OPT re-run for a Clarabel backend.** It does **not** block G-SUB-OPT at M1 on `fsci-opt`/`fmine-lp` (§61.6), or G-WAR-02 and G-SEC-01 on non-durable keys |
+| OPEN-OWN-17 | — (C008 VER) | Admission of non-suite pure-Rust solver crates, starting with Clarabel 0.11.1 (FE-17's scope) | admit with pins and an independent checker; suite-only | **fail-closed:** the M0 spike runs in scratch or dev only; no production `Cargo.toml` links Clarabel until ruled; `fsci-opt` and `fmine-lp` are the fallbacks. The cost of this default is named in §69.4 | C008; DR-X2-12 | **any production manifest linking Clarabel (FD-09); the G-SUB-OPT re-run for a Clarabel backend.** It does **not** block G-SUB-OPT at M1 on `fsci-opt`/`fmine-lp` (§61.6), M1 confirmation minting (OPEN-SEC-02 is DESIGN, §63.9), or FD-21 (OPEN-OWN-19) |
-| OPEN-OWN-19 | OPEN-R1-05; OPEN-WAR-03 | Signer custody and algorithm | air-gapped host with Ed25519; HSM or enclave | air-gapped `forl-signer`; algorithm by ADR, Ed25519 a candidate; M0 uses development keys only | DR-X5-1 | **production human-root keys and the key ceremony; the signature dependency slot of `forl-verify` and the Warrant verifier** |
+| OPEN-OWN-19 | OPEN-R1-05; OPEN-WAR-03 | Signer custody, algorithm and the FD-21 signature crate (one decision: the crate follows the algorithm) | air-gapped host with Ed25519; HSM or enclave; for the crate, the suite precedent `ed25519-dalek =3.0.0` (frankensearch `Cargo.toml:186` @ `8de81f7f`; [U] on FORL's nightly) or another pinned crate | air-gapped `forl-signer`; algorithm by ADR, Ed25519 a candidate; FD-21 provisionally pinned for **non-durable** M0–M1 dev keys only | DR-X5-1 | **production human-root keys and the key ceremony; durable keys or tokens signed through FD-21; the signature dependency slot of `forl-verify` and the Warrant verifier** |
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §59 foundation dependency ledger @@
-| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate) | `forl-signer`, `forl-verify`, `forl-warrantd` | pin; non-suite: provisional for non-durable M0–M1 keys; durable signing waits on OPEN-OWN-17 and OPEN-OWN-19 (§69.2) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
+| FD-21 | one signature crate (algorithm by ADR; Ed25519 a candidate; suite precedent `ed25519-dalek =3.0.0` in frankensearch) | `forl-signer`, `forl-verify`, `forl-warrantd` | pin; non-suite: provisional for non-durable M0–M1 keys; durable signing waits on OPEN-OWN-19 (§69.2) | G-WAR-02, G-SEC-01 | M0 dev keys only, non-durable (§63.3) |
```

### R2-cc_3-10 · high · architecture (swarm executability): the world, gym and arena chain waits on every L1 card; build an L0 walking skeleton and upgrade rungs through G-SP-ADMIT

- **Target.** `14_partXI.md` BD-119 «Disclosed L0 yield-vector cards», BD-120 «`forl-flowsheet`», BD-187 «G-Q001». Lands
  in `gen_partXI/beads_b.txt` (ids 119, 120, 187, new).
- **Category.** Architecture.

**Rationale.**
- The M1 exit chain is 26 beads (generator output; reproduced):
  BD-001 → … → BD-111 → **BD-112** → **BD-120** → BD-142 → BD-144 → BD-147 → BD-149 → BD-159 → BD-160 → BD-168 → BD-169
  → BD-185 → BD-186 → BD-187 → BD-213.
- BD-120 (`forl-flowsheet`) depends on all nine card beads, BD-112..BD-119: CDU/VDU, the FCC with heat balance,
  hydrotreating, the reformer at L2, the coker, the H₂ and sulfur chain, offsites, and the L0 families.
- Everything downstream waits for the slowest card: truth, observe, world, gym, arena, surface and the MCP projection.
  BD-149 alone has 12 dependencies.
- The plan already has the right mechanism: G-SP-ADMIT admits "rung r + 1 … for unit u and class d only when all five
  hold", and the ladder starts at L0.
- **Fix.** Build the flowsheet first on L0 yield vectors for every M1 unit, then upgrade each unit to L1 through a
  G-SP-ADMIT record. The integration-heavy beads (BD-142..BD-205) can then start on a closed C0 world while the card
  authors work in parallel.
- No claim weakens. G-Q001 (BD-187) and G-SP-03a (BD-153) gain a dependency on the rung-admission bead, so the first
  claim still runs on admitted L1 rungs.

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/beads_b.txt ids 119, 120, 187; new bead in WP-M1-02)
+++ b/planning/plan_parts/14_partXI.md
@@ WP-M1-02 @@
-| BD-119 | 1 | Disclosed L0 yield-vector cards for the remaining M1 families | BD-111 | Eight families: isomerization, alkylation, hydrocracker, visbreaker, SDA, lubes, asphalt (meta's seven) plus polymerization (§17); vectors plus element closure, labelled L0 in every output, no model-maintenance credit. | e2e |
+| BD-119 | 0 | L0 yield-vector cards for every M1 unit: the walking-skeleton rung | BD-111 | The eight disclosed families (isomerization, alkylation, hydrocracker, visbreaker, SDA, lubes, asphalt, polymerization; §17) **and** L0 vectors for CDU/VDU, FCC, HT, reformer, coker, the H₂/sulfur chain and offsites; vectors plus element closure, labelled L0 in every output, no model-maintenance credit. | e2e |
-| BD-120 | 0 | `forl-flowsheet`: graph, recycles, tear sets, utilities and offsites | BD-112, BD-113, BD-114, BD-115, BD-116, BD-117, BD-118, BD-119, BD-056 | Converged flowsheet closes C0 per element; tear nonconvergence → 107; offsite capacity exceeded → 111; no float residual is absorbed silently. | e2e refusal |
+| BD-120 | 0 | `forl-flowsheet`: graph, recycles, tear sets, utilities and offsites, built on the L0 rung | BD-119, BD-056 | Converged L0 flowsheet closes C0 per element; tear nonconvergence → 107; offsite capacity exceeded → 111; no float residual is absorbed silently. A unit's rung is swappable without a graph change (L1 cards enter through BD-302). | e2e refusal |
+| BD-302 | 0 | G-SP-ADMIT: L1 rung admission per unit and decision class (§13; ADR-019) | BD-120, BD-112, BD-113, BD-114, BD-115, BD-116, BD-117, BD-118, BD-206 | For each card, the five G-SP-ADMIT conditions are recorded per (unit, class); an unadmitted rung keeps L0 and labels outputs so (106 outside the validity box). Liveness: a card that fails one ORC subcase is not admitted, and its unit stays L0. | gate |
@@ WP-M1-10 @@
-| BD-187 | 0 | G-Q001 (alias GATE-Q001), the M1 exit claim | BD-185, BD-186, BD-174, BD-168 | Applies §66.4 to the frozen `StudyDecl` on a fresh confirmation block from BD-183: α = .01 and power .90; paired seasons on ≥ 3 named IMP-1-admissible families with disjoint clusters; BL casts and applicable foils pass G-GYM-02 (BD-168); a negative control where the LP is known to lose, a placebo, B7's failed family on the record, scripts and evidence digests in `evidence/`; reported in two halves. Narrowed exit (FE-04, DR-11): when fewer than three families can be powered at the measured σ_paired, it exits on the ≥ 1 named families that can. Zero qualified families leaves the gate open. | study gate |
+| BD-187 | 0 | G-Q001 (alias GATE-Q001), the M1 exit claim | BD-185, BD-186, BD-174, BD-168, BD-302 | Applies §66.4 to the frozen `StudyDecl` on a fresh confirmation block from BD-183, on a world whose scored units are at their admitted L1 rungs (BD-302): α = .01 and power .90; paired seasons on ≥ 3 named IMP-1-admissible families with disjoint clusters; BL casts and applicable foils pass G-GYM-02 (BD-168); a negative control where the LP is known to lose, a placebo, B7's failed family on the record, scripts and evidence digests in `evidence/`; reported in two halves. Narrowed exit (FE-04, DR-11): when fewer than three families can be powered at the measured σ_paired, it exits on the ≥ 1 named families that can. Zero qualified families leaves the gate open. | study gate |
```

BD-153 (G-SP-03a on "the production M1 world") gains BD-302 as well, so the rate predicate is measured on L1 rungs.

### R2-cc_3-11 · high · feature (long-run value): reliability and turnaround levers (≈ 35% of value) have no truth-plausibility measurement path

- **Targets.** `13_partX.md` §68.1 «| F4 |», §68.2 «| RISK-11 |», §64.10 «**Reliability.**» and §66.9 (a new row).
  `14_partXI.md` gains new beads (lands in `gen_partXI/beads_c.txt`, WP-M2-04 and WP-M4-01).
- **Category.** Feature, long-run value, public data.

**Rationale.**
- §64.10 and C073 put reliability, fouling and turnaround levers at about 35% of capturable value. F4 says the gym
  "measured nothing that mattered" if these are never powered. Its early warning is "per-lever N for reliability above
  the compute budget".
- Compute is not the binding constraint. Turnarounds need 300–2,000 refinery-years per policy pair (C072). At the
  interim 100 refinery-years per core-hour that is ≤ 20 core-hours per pair; at the 300 target it is ≤ 6.7 (derived).
  Both fit one 32-core-hour nightly lane (OPEN-OWN-16 default).
- The binding constraint is whether the truth model's failure and upset dynamics resemble real refineries. If they do
  not, a powered win on FOIL-1 and the deferral levers is a win against a fiction.
- The plan names the public evidence (§48.1, "When does a unit upset or flare?"): TCEQ ST-25 with unit FIN/EPN since
  2003, SCAQMD ST-21, BAAQMD ST-17/-18, NRC FED-26, FIRMS GEO-09 and VIIRS Nightfire GEO-07.
- §21 designs "IW-23 public priors … ungated" at M2/M2′. But Part XI has no IW-23 bead, and no gate compares truth-model
  upset rates with those records.
- **Fix.**
  - An IW-23 bead at M2′.
  - A new R-kind plausibility gate, G-INTEG-06, at M4 before any marked Reliability claim.
  - F4's early warning rewritten to watch the binding constraint.
- Rights: ST-25 and the BAAQMD rows are `C/FR {at,tu}` (Appendix I), so the priors and the gate are internal-lane
  calibration (LANE-CAL-C). No public claim is made.
- G-INTEG-06 is a new id (0 occurrences in the plan).

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §64.10 @@
 - **Reliability.** About 64–159 quarters for $0.25/bbl (DR-X1-2). Turnarounds need 300–2,000 refinery-years per policy
   pair (C072). These levers are about 35% of capturable value (C073 VER).
+  At the interim 100 refinery-years per core-hour that is ≤ 20 core-hours per policy pair, and ≤ 6.7 at the 300 target
+  (derived), within one nightly lane. The binding constraint is truth-model validity, gated by G-INTEG-06.
@@ §66.9 (after G-INTEG-05) @@
+| G-INTEG-06 | §21.13 (R2) | M4 | R | Upset and outage plausibility: the truth model's unit-class rates of unplanned events (upsets, emission events, flaring episodes, unplanned shutdowns) fall inside public-record bands built from IW-23 priors (TCEQ ST-25 by unit class; SCAQMD ST-21; BAAQMD ST-17/-18; NRC FED-26), with declared inputs vs scored outputs and a negative control (a truth model with rates ×10 fails); internal lane only (Tier C sources) | no marked Reliability or turnaround claim; FOIL-1 wins are reported as `ModelConditional` | forl-integrity, forl-events |
@@ §68.1 @@
-| F4 | **The gym measured nothing that mattered.** Planning levers were powered, but reliability, fouling and turnaround levers (≈ 35% of value, C073) never were | per-lever N for reliability above the compute budget at every phase | lever-specific power; long raw seasons; marked seasons only after the four checks (FE-21); BET-19 | **High** |
+| F4 | **The gym measured nothing that mattered.** Planning levers were powered, but reliability, fouling and turnaround levers (≈ 35% of value, C073) never were, or were powered against an unrealistic failure model | G-INTEG-06 fails or stays unrun at M4; per-lever N above the compute budget (≤ 20 core-hours per turnaround pair at the interim rate, so compute is rarely binding; §64.10) | lever-specific power; long raw seasons; IW-23 public priors (M2′) and G-INTEG-06 before marked seasons; the four checks (FE-21); BET-19 | **High** |
@@ §68.2 @@
-| RISK-11 | Slow levers never powered (F4) | High | per-lever N; raw long seasons; claims narrowed by lever | gym lead | G-M1-GYM-POWER; C072 |
+| RISK-11 | Slow levers never powered, or powered against an unrealistic failure model (F4) | High | per-lever N; raw long seasons; IW-23 priors; claims narrowed by lever | gym lead | G-Q001's power arm (R2-cc_3-19); G-INTEG-06; C072 |
```

```diff
--- a/planning/plan_parts/14_partXI.md   (new beads in gen_partXI/beads_c.txt)
+++ b/planning/plan_parts/14_partXI.md
+| BD-314 | 1 | IW-23 public reliability priors (§21): unit-class upset and outage base rates from ST-25, ST-21, ST-17/-18, FED-26 and GEO-09, with reviewed failure-mode classification | BD-069, BD-312, BD-146 | Each rate is `Reported`/`Transferred` with source, vintage and licence row (Tier C internal). "An emission event is not a failure": classification into failure modes is a reviewed step with two reviewers' agreement recorded. Liveness: a planted duplicate event (the same FIN/EPN and window reported twice) is deduplicated. | ingest study |
+| BD-315 | 1 | G-INTEG-06 upset and outage plausibility (M4) | BD-314, BD-260 | The §66.9 predicate. Run before any marked Reliability or Capital season (FE-21's checks); results labelled internal. | gate study |
```

### R2-cc_3-12 · high · correctness: "PD matrix at 8/8" cannot pass at M0 or M1, and nothing produces it

- **Targets.** `13_partX.md` §64.6 «The matrix is re-run at each milestone exit and must stay 8/8» and §64.12 M1 row «the
  PD matrix at 8/8». `14_partXI.md` gains a new bead (lands in `gen_partXI/beads_b.txt`, WP-M1-13).
- **Category.** Correctness: a gate that cannot pass.

**Rationale.**
- §64.6 requires every exit to keep 8/8. PD-07 ("severity plus maintenance-deferral exploit … FOIL-1 encodes it") is
  killed only by RGX, and FOIL-1 is "active from M4 (DR-I-M3)" (§64.9).
- DR-04 and BD-143 ship no damage mechanism before M4. INV-VV-07 scopes foils to the battery's active levers.
- So PD-07 cannot be planted in its real form at M0 or M1. "8/8 at M1" (§64.12) is unreachable without a toy that
  INV-VV-07 forbids.
- Other PDs need M1 slices: PD-05 needs `forl-opt`, PD-06 `forl-market`, PD-04 the thermo bridge, PD-02 the assay and
  blend path, PD-03 tankage. "8/8 at each milestone exit" therefore fails at M0 too.
- No bead in Part XI mentions any PD id.
- **Fix.** Phase the matrix by killing slice. Make it N/N over the admitted PDs, with 8/8 from the M4 exit. Add a
  producer that the exit beads re-run.

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §64.6 @@
-**DESIGN.** Every PD is a permanent planted case of the gate that kills it. The matrix is re-run at each milestone
-exit and must stay 8/8.
+**DESIGN.** Every PD is a permanent planted case of the gate that kills it. A PD enters the matrix at the first exit
+where its killing tier's slice exists (INV-VV-06, INV-VV-07):
+- M0: PD-08 (RGR), and PD-01 if the K-factor path is in the M0 subset [U];
+- M1: PD-01..06 and PD-08, since PD-02, -03, -04, -05 and -06 need assay/blend, tankage, the thermo bridge,
+  `forl-opt` and `forl-market`;
+- M4: PD-07, since FOIL-1 is active from M4 (§64.9).
+
+The matrix is re-run at each milestone exit and must be N/N over the admitted PDs, and 8/8 from the M4 exit. A PD
+that leaves the matrix is a defect, never a scope change.
@@ §64.12 @@
-| M1 | `forl-verify` (digest chain plus C0); `forl-conformance`; RG0-02/04/05, RG0-06, RG0-07 (M1 arm), RG1-01/02, RG2-02..04, RG3-02..06, RG4-01..03, RG5-02 (C1), RG5-03, RGV-01/02 (HCW1), RGX-01..06, RGR-10; the PD matrix at 8/8 |
+| M1 | `forl-verify` (digest chain plus C0); `forl-conformance`; RG0-02/04/05, RG0-06, RG0-07 (M1 arm), RG1-01/02, RG2-02..04, RG3-02..06, RG4-01..03, RG5-02 (C1), RG5-03, RGV-01/02 (HCW1), RGX-01..06, RGR-10; the PD matrix at 7/7 (PD-07 enters at M4, §64.6) |
```

```diff
--- a/planning/plan_parts/14_partXI.md   (new bead in gen_partXI/beads_b.txt, WP-M1-13; exit beads list it)
+++ b/planning/plan_parts/14_partXI.md
+| BD-298 | 1 | PD matrix (§64.6) as permanent planted cases, phased by killing slice | BD-087, BD-206, BD-129, BD-137, BD-303 | Each admitted PD is planted in its killing gate and recorded with the §64.6 ablation (dropping B loses PD-01, -02, -05; RGR loses PD-08). N/N over the PDs admitted at this exit. Re-run by every exit bead from M1 (BD-213, BD-242, BD-259, BD-268, …); PD-07 joins at BD-268 through FOIL-1. | gate |
```

---

## Medium

### R2-cc_3-13 · medium · architecture (substrate value): gate G-RT-01 on asupersync's DPOR explorer coverage, not on a fixed seed range

- **Target.** `12_partIX.md` §58.7 «at seeds 0..999 in CI with DPOR».
- **Category.** Architecture: use the substrate to its full value.

**Rationale.**
- A fixed seed range keeps re-proving the same schedules. After the first green run it can only fail when code changes,
  never because a new interleaving is found.
- asupersync 0.7.0 ships the tooling for coverage-driven exploration: `lab::{ScheduleExplorer, DporExplorer,
  ExplorerConfig}` (`src/lab/explorer.rs:529, :809, :110`).
- Its `ExplorationReport` (`:302`) carries `total_runs`, `unique_classes` (Mazurkiewicz/Foata classes), `violations`
  with reproducer seeds, `coverage` and `top_unexplored`. The tag also has `replay_minimization.rs` and
  `schedule_minimizer.rs`.
- §58.7 already rules that the trace fingerprint is version-scoped (C005), so coverage is recorded per asupersync
  version, and an upgrade reopens G-RT-01 as §58.8 says.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §58.7 @@
-- **The lab matrix** (RR4 §11, line 302), at seeds 0..999 in CI with DPOR:
+- **The lab matrix** (RR4 §11, line 302), run with asupersync's `DporExplorer` (`src/lab/explorer.rs:809`). Each
+  scenario runs over a pinned regression set (seeds 0..999 plus every seed that ever failed, after
+  `schedule_minimizer`) and a rotating window whose base seed derives from the commit digest. It gates on the
+  `ExplorationReport`: zero violations; the count of unique trace classes reported and not falling between commits
+  without an ADR; and `top_unexplored` printed. The class count is per asupersync version (C005). The scenarios are:
```

### R2-cc_3-14 · medium · correctness (long-run value): G-M2P-FINDING cannot fail; add a salted-finding liveness arm

- **Target.** `13_partX.md` §66.5 «| G-M2P-FINDING |».
- **Category.** Correctness: a gate that cannot fail.

**Rationale.**
- The predicate passes on "≥ 1 finding … or an honest null", and its Fail column says "counts toward KILL-M2-OVERLAY",
  whose trigger is "two pilot nulls". So an honest null both passes the gate and moves toward the kill.
- The gate's verdict carries no information. A null from an overlay that could not have seen a $2M/yr effect is
  indistinguishable from a real null.
- This is the plan's main real-world value measurement (M2-PILOT). It needs INV-VV-01's two directions: a planted case
  that must be found, and an honest control.
- **Fix.** Give the gate three outcomes plus a salted-copy power arm.
- The pilot agreement must allow salting a sealed copy (G-DATA-01): **[U]**.

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.5 @@
-| G-M2P-FINDING | Pilot | R | ≥ 1 finding ≥ $2M/yr or ≥ 0.5%, attested `Reviewed{against}`, or an honest null | counts toward KILL-M2-OVERLAY | forl-recon, forl-render |
+| G-M2P-FINDING | Pilot | R | The outcome is one of `Finding` (≥ $2M/yr or ≥ 0.5%, attested `Reviewed{against}`), `HonestNull` or `Unattested`. **Power arm (INV-VV-01):** a known effect of that size planted in a sealed shadow copy of the site's own data (for example a meter bias or a giveaway offset) is found by the same pipeline and review protocol, blind to the reviewers. Pass: `Finding`, or `HonestNull` with the power arm passed. Fail: `Unattested`, or the power arm missed (a null is then uninformative). Requires the pilot agreement to allow salting a sealed copy (G-DATA-01) [U] | KILL-M2-OVERLAY counts only `HonestNull`s whose power arm passed; a missed power arm repairs the overlay first | forl-recon, forl-render |
```

### R2-cc_3-15 · medium · consistency: G-M5-ADOPT and KILL-M5-SCALE count different things and leave a dead zone

- **Targets.** `13_partX.md` §66.6 «| G-M5-ADOPT |» and §67.2 «| KILL-M5-SCALE |».
- **Category.** Consistency.

**Rationale.**
- G-M5-ADOPT passes on "≥ 3 pilot sites, or ≥ 5 institutional or research teams", and its Fail column points to
  KILL-M5-SCALE.
- KILL-M5-SCALE fires on "< 2 multi-site deployments". That is a different unit: a deployment spanning several sites is
  not a pilot site.
- With 2 pilot sites and 4 teams, the gate fails and the kill does not fire, so there is no defined fallback.
- **Fix.** One unit, the deployment site (a distinct refinery site with a signed pilot running at least one G-M2P gate),
  and a scoped band between pass and kill.

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.6 @@
-| G-M5-ADOPT | M5 | X | ≥ 3 pilot sites, or ≥ 5 institutional or research teams | KILL-M5-SCALE | program |
+| G-M5-ADOPT | M5 | X | ≥ 3 deployment sites (a distinct refinery site with a signed pilot running ≥ 1 G-M2P gate), or ≥ 5 institutional or research teams. Scoped band: 2 sites or 3–4 teams → single-site plus regional-benchmark claims, with multi-site claims named for the sites that exist | below the band: KILL-M5-SCALE | program |
@@ §67.2 @@
-| KILL-M5-SCALE | M5 | < 2 multi-site deployments | single site plus regional benchmark | multi-site product claims |
+| KILL-M5-SCALE | M5 | < 2 deployment sites and < 3 teams (G-M5-ADOPT's unit) | single site plus regional benchmark | multi-site product claims |
```

### R2-cc_3-16 · medium · consistency: OPEN-DEL-03 and BD-078 contradict §66.3 and the M0 inventory

- **Targets.** `14_partXI.md` §70.13 «| Two external reviewers |», §70.16 «| OPEN-DEL-03 |», BD-077 and BD-078. Lands in
  `gen_partXI/tmpl.md` and `gen_partXI/beads_a.txt` (ids 77, 78).
- **Category.** Consistency.

**Rationale.**
- §66.3's G-M0-FIDELITY passes on parity plus ≥ 90% blind fidelity. The reviewers appear only in the kill arm ("two
  reviewers find no lift: KILL-M0-1").
- §70.16 says the reviewers' absence means "the gate cannot pass; M0 exit waits". BD-078 depends on BD-077, the review,
  so the gate record cannot close without reviewers.
- Yet the generated M0 inventory permits BD-078 "Pass, or Fail/Pending under its registered scoped disposition".
- That is three readings of one gate. The §66 one should govern: the reviewers feed a kill arm, never the pass.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §70.13 (gen_partXI/tmpl.md) @@
-| Two external reviewers | G-M0-FIDELITY | BD-017 | gate stays open; KILL-M0-1 is not fired by absence (OPEN-DEL-03) |
+| Two external reviewers | KILL-M0-1 (reviewer arm) | BD-017 | the reviewer arm stays Pending and is recorded at the M0 exit; G-M0-FIDELITY's pass does not depend on it; absence never fires KILL-M0-1 (OPEN-DEL-03) |
@@ §70.16 (gen_partXI/tmpl.md) @@
-| OPEN-DEL-03 | Who are the two external G-M0-FIDELITY reviewers? | the gate cannot pass; M0 exit waits; KILL-M0-1 is not fired by absence |
+| OPEN-DEL-03 | Who are the two external reviewers for KILL-M0-1's "no lift" arm? | G-M0-FIDELITY passes or fails on parity and blind fidelity alone (§66.3); the reviewer arm is recorded Pending at the M0 exit; absence never fires KILL-M0-1 |
@@ BD-077, BD-078 (gen_partXI/beads_a.txt; BD-104 gains an O line observing BD-077) @@
-| BD-077 | 1 | External review: lift over EIA/EDGAR *(exempt: outreach)* | BD-073, BD-017 | Two reviewers rate lift on a fixed question set; ratings and reasons stored verbatim by role. | human gate |
-| BD-078 | 0 | G-M0-FIDELITY (alias GATE-M0-FIDELITY) and the KILL-M0-1 decision | BD-076, BD-075, BD-077 | Pass: ≥ 90% blind plus reader parity. Blind < 80%, or both reviewers finding no lift, fires KILL-M0-1 (public delivery narrows to fixtures). 80–< 90% → repair and retest, or a scoped transition recorded as such (FE-04). | gate |
+| BD-077 | 1 | External review: lift over EIA/EDGAR, and KILL-M0-1's reviewer arm *(exempt: outreach)* | BD-073, BD-017 | Two reviewers rate lift on a fixed question set; ratings and reasons stored verbatim by role. Both finding no lift fires KILL-M0-1 (public delivery narrows to fixtures); fewer than two reviewers records the arm Pending. | human gate |
+| BD-078 | 0 | G-M0-FIDELITY (alias GATE-M0-FIDELITY) and KILL-M0-1's fidelity arm | BD-076, BD-075 | Pass: ≥ 90% blind plus reader parity. Blind < 80% fires KILL-M0-1 (public delivery narrows to fixtures). 80–< 90% → repair and retest, or a scoped transition recorded as such (FE-04). | gate |
```

### R2-cc_3-17 · medium · feature (agent-native): 702 `same_tick_conflict` exits 2 ("usage"); give it a per-subcase exit and a typed re-plan fix

- **Target.** `12_partIX.md` §60.9 `RefusalRow` «subcases: Vec<SubcaseKey>», `FixKind`, and the row «| 701–707, 709–714
  |».
- **Category.** Feature, agent-native operation.

**Rationale.**
- R1 settled that a same-tick conflict is 702 subcase `same_tick_conflict`, with no new code. This proposal keeps that.
- But the subcase inherits 702's exit 2, "usage". An agent reading exit 2 concludes its request was malformed. The truth
  is that the move was valid and lost a race to a named `MoveId` at the same tick (§25.4). That is exit 6's meaning:
  "conflict, stale anchor or frozen record".
- No `FixKind` says "re-plan against the new state". `Reanchor` is about anchors, and `DeclarePrecedence` would invite
  the agent to rewrite the order.
- `next_actions` already exists in the refusal envelope (§41), so the gap is only in the typed registry.
- **Fix.** Let a subcase override exit and fix, then add one `FixKind` variant.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.9 RefusalRow @@
-    subcases: Vec<SubcaseKey>,               // typed detail, e.g. lookahead source
+    subcases: Vec<Subcase>,                  // typed detail, e.g. lookahead source; Subcase { key: SubcaseKey,
+                                             //   exit: Option<ExitCode>, fix: Option<FixKind> } overrides the row
@@ FixKind @@
-    AddMeasurement, DeclareIntegralPeriod, DeclarePrecedence, ResolveEffectFirst, RegisterStudy, ObtainRights }
+    AddMeasurement, DeclareIntegralPeriod, DeclarePrecedence, ResolveEffectFirst, RegisterStudy, ObtainRights,
+    ReplanAfter { winner: MoveId, at: SimTimeNs } }   // re-read state after the winning move, then decide again
@@ §60.9 table, 701–714 row (only the 702 cell changes) @@
-| 701–707, 709–714 | season_ended (**2**), move_precheck_failed (**2**; subcase `same_tick_conflict`: a Class-9 move that loses a same-tick claim on a tank, unit or budget, payload names the winning `MoveId`, §25.4), read_outside_access_class (**7**), hard_requirement_breach (**7**), confirmation_without_precommit, alpha_budget_exhausted, card_missing_required_fixed_slot (707; §10.4), battery_mutated (**6**), wake_budget_exhausted (**4**), standing_order_without_trigger_or_expiry, leaderboard_frozen_mark_audit (**8**), hindcast_without_cutoff, model_conditional_promotion | StudyLaw | 3 unless shown | forl-gym, forl-arena | `REF-GYM-001..014` |
+| 701–707, 709–714 | season_ended (**2**), move_precheck_failed (**2**; subcase `same_tick_conflict` exits **6** with `fix = ReplanAfter { winner, at }`: a Class-9 move that loses a same-tick claim on a tank, unit or budget, payload names the winning `MoveId`, §25.4), read_outside_access_class (**7**), hard_requirement_breach (**7**), confirmation_without_precommit, alpha_budget_exhausted, card_missing_required_fixed_slot (707; §10.4), battery_mutated (**6**), wake_budget_exhausted (**4**), standing_order_without_trigger_or_expiry, leaderboard_frozen_mark_audit (**8**), hindcast_without_cutoff, model_conditional_promotion | StudyLaw | 3 unless shown | forl-gym, forl-arena | `REF-GYM-001..014` |
```

Gate: G-SG-01's gym arm gains two tasks. An agent that receives 702/`same_tick_conflict` must re-read state and either
re-plan or stand down; resubmitting the identical move fails the task. The registry lint checks that a subcase exit
override still obeys "family rule or listed exception".

### R2-cc_3-18 · medium · dedupe: §70.12 restates §60.4 and has drifted; G-SP-08 exists in three copies

- **Targets.**
  - `14_partXI.md` §70.12 table (lands in `gen_partXI/tmpl.md`);
  - `12_partIX.md` §60.4 table and §61.6 «| G-SP-08 |».
- **Category.** Dedupe.

**Rationale.**
- §70.12 copies §60.4 row by row and adds a "Late edges made features" column, and the copies have drifted:
  - §70.12's M2 row drops "emissions: further species (§19)";
  - §70.12's M3 row drops "(only on a measured miss, §61.3)" from `dual-simplex`;
  - §70.12's M0 row lists warrant `invariants` and signer `custody-proof` as features, where §60.4 creates those
    crates.
- §60.4 is the single home: `xtask lint deps` reads `registries/crates.toml`, which §60.3–§60.4 define. Move the one
  unique column there and leave a pointer.
- G-SP-08's predicate appears word for word in §61.6, in §66.4 and (by §61.6's own note) in Part I. Keep §66.4.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §60.4 @@
-| Phase | Crates created (count) | Features enabled on earlier crates |
-|---|---|---|
-| WK0 | types, registry, runtime, store, src, xtask (6) | — |
-| M0 | qty, wire, claim, basis, stream, balance, clock, ingest, crosswalk, public (site table), matdb (manifest, **no assay**), cli, vv, fsim-worker (parity), **warrant (`invariants`), signer (`custody-proof`)** (16) | vv: `vv-m0` |
+| Phase | Crates created (count) | Features enabled on earlier crates | Late edges made features |
+|---|---|---|---|
+| WK0 | types, registry, runtime, store, src, xtask (6) | — | — |
+| M0 | qty, wire, claim, basis, stream, balance, clock, ingest, crosswalk, public (site table), matdb (manifest, **no assay**), cli, vv, fsim-worker (parity), **warrant (`invariants`), signer (`custody-proof`)** (16) | vv: `vv-m0` | matdb → assay (M1 `assay`) |
-| M1 | assay, thermo-bridge, unitops, flowsheet, **emissions (`co2-so2`)**, tankage, recon, plan, opt, contract, rulebook, ledger, gym-contract, calib, truth, observe, events, plannermodel, archetype, market, calib-market, world, scenario, gym, marks, baselines, arena, surface, render, verify, conformance, fa-bridge (prequal), **mcp (`minimal`)** (33) | warrant: `full`; matdb: `assay`; public: `archetype`, `recon`; cli: `surface`; vv: `vv-m1` |
-| M2 (both branches) | whatif, policy, warrantd (dormant), dispatch-null, geo-sa (5) | arena: `confirmation`; public: `geo-sa`; signer: `ceremony`; mcp: `full`; M2-PILOT: recon `rcn0-parity`; emissions: further species (§19) |
+| M1 | assay, thermo-bridge, unitops, flowsheet, **emissions (`co2-so2`)**, tankage, recon, plan, opt, contract, rulebook, ledger, gym-contract, calib, truth, observe, events, plannermodel, archetype, market, calib-market, world, scenario, gym, marks, baselines, arena (dev lane plus the sealed G-Q001 slice, R2-cc_3-02), surface, render, verify, conformance, fa-bridge (prequal), **mcp (`minimal`)** (33) | warrant: `full`; matdb: `assay`; public: `archetype`, `recon`; cli: `surface`; vv: `vv-m1` | opt → clarabel (blocked by OPEN-OWN-17) |
+| M2 (both branches) | whatif, policy, warrantd (dormant), dispatch-null, geo-sa (5) | arena: `confirmation` (the full lane); public: `geo-sa`; signer: `ceremony`; mcp: `full`; M2-PILOT: recon `rcn0-parity`; emissions: further species (§19) | warrantd → four M5 adapters |
```

The M3–M6 rows gain `| — |`.

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/tmpl.md, §70.12)
+++ b/planning/plan_parts/14_partXI.md
@@ §70.12 @@
-A crate may depend only on crates created in its own milestone or earlier. A later edge is a named feature. BD-024
-builds each row's closure alone. Counts follow §60.4 (71 crates).
-
-| Milestone | Crates created (count) | Features enabled on earlier crates | Late edges made features |
-|---|---|---|---|
-| WK0 | types, registry, runtime, store, src, xtask (6) | — | — |
-| M0 | qty, wire, claim, basis, stream, balance, clock, ingest, crosswalk, public, matdb, cli, vv, fsim-worker, warrant, signer (16) | `vv-m0`; warrant `invariants`; signer `custody-proof` | matdb → assay (M1 `assay`) |
-| M1 | assay, thermo-bridge, unitops, flowsheet, emissions, tankage, recon, plan, opt, contract, rulebook, ledger, gym-contract, calib, truth, observe, events, plannermodel, archetype, market, calib-market, world, scenario, gym, marks, baselines, arena, surface, render, verify, conformance, fa-bridge, mcp (33) | warrant `full`; matdb `assay`; public `archetype`, `recon`; cli `surface`; `vv-m1` | opt → clarabel (blocked by OPEN-OWN-17) |
-| M2 | whatif, policy, warrantd, dispatch-null, geo-sa (5) | arena `confirmation`; public `geo-sa`; signer `ceremony`; mcp `full`; recon `rcn0-parity` (pilot) | warrantd → four M5 adapters |
-| M3 | treasury, tui, search-worker, gymnasium (4) | world `books`; opt `dual-simplex`; matdb `packs`; fa-bridge `production`; market MX2 | — |
-| M4 | integrity, capital, workforce (3) | plan `scheduling`; world `workforce` | — |
-| M5 | dispatch-{etrm-file, nomination-file, lims-req, cmms-req} (4) | warrantd adapter features; world `multi-site`, `regional-market`; capital `scored` | — |
-| M6 | — (0) | fsim-worker `l3-physics`; unitops L2/L3 | — |
+A crate may depend only on crates created in its own milestone or earlier; a later edge is a named feature. The
+creation schedule, the features enabled per milestone and the late edges have one home, §60.4 (71 crates).
+BD-024 builds each §60.4 row's closure alone.
```

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §61.6 @@
-| G-SP-08 | Same world, seed and pins give identical C0 ledgers across ISAs for thermo-free worlds and on one host for thermo-bearing worlds (FD-06 `one-host` ceiling; §61.5), and identical C1 trajectories on one ISA (one host if thermo-bearing) at 1/2/4/8 workers (FE-08; = Part I's row) | M1 |
+| G-SP-08 | §66.4 (single home); this Part supplies its §61.5 class and host-scope rules | M1 |
```

### R2-cc_3-19 · medium · dedupe / consistency: G-M1-ORACLES and G-M1-GYM-POWER duplicate other gates under new ids

- **Target.** `13_partX.md` §66.4 «| G-M1-ORACLES |» and «| G-M1-GYM-POWER |», and §66.7.
- **Category.** Dedupe, consistency.

**Rationale.**
- G-M1-ORACLES ("the §64.7 M0–M1 subset green per subcase…") is G-VV-RG2-01's M1 arm ("the M0–M1 oracle subset, per
  subcase").
- G-SP-02 is the `forl-unitops` slice of the same test, and Part XI already merges them: BD-206 is "G-VV-RG2-01: the M1
  oracle subset (includes G-SP-02)".
- The three rows give different Fail consequences:
  - "rows stay `Estimated`; dependent claims withheld";
  - "the parameter stays `Estimated` with a widened band";
  - RG2-01's own.
- G-M1-GYM-POWER ("the flagship contrast at power .90 and α .01 … under a frozen `StudyDecl`") is G-Q001's power arm.
  G-Q001 states the same α and power.
- Neither id appears in Part XI (R2-cc_3-01).
- **Fix.** Make them aliases with one Fail column. RISK-11's link to G-M1-GYM-POWER is updated by R2-cc_3-11.

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §66.4 @@
-| G-M1-ORACLES | P | The §64.7 M0–M1 subset green per subcase, with the five `[R]` items two-source verified (ORC-18 source-only) | rows stay `Estimated`; dependent claims withheld | forl-vv |
+| G-M1-ORACLES | P | **Alias** of G-VV-RG2-01's M1 arm (§64.5), which includes G-SP-02's `forl-unitops` slice; the five `[R]` items two-source verified (ORC-18 source-only) | as G-VV-RG2-01: rows stay `Estimated`; dependent claims withheld | forl-vv |
-| G-M1-GYM-POWER | K | The flagship contrast at power .90 and α .01 (DR-I-M5) under a frozen `StudyDecl`, after the dev-lane endpoint is measured (DR-X3-10); 0 conservation or safety gaming | no M1 power or leaderboard claim; KILL-GYM-PAIR if the variance ratio < 20 | forl-gym, forl-arena |
+| G-M1-GYM-POWER | K | **Alias** of G-Q001's power arm: the flagship contrast at power .90 and α .01 (DR-I-M5) under a frozen `StudyDecl`, after the dev-lane endpoint is measured (DR-X3-10); 0 conservation or safety gaming | as G-Q001; KILL-GYM-PAIR if the variance ratio < 20 | forl-gym, forl-arena |
@@ §66.7 @@
 | `GATE-Q001` | alias | G-Q001 |
+| `G-M1-ORACLES`, `G-SP-02` (its unitops slice) | alias | G-VV-RG2-01 (M1 arm) |
+| `G-M1-GYM-POWER` | alias | G-Q001 (power arm) |
```

### R2-cc_3-20 · medium · feature (swarm executability): a bead-size lint derived from `loc_budget.toml`

- **Target.** `14_partXI.md` BD-027 «`xtask loc` and `registries/loc_budget.toml`». Lands in `gen_partXI/beads_a.txt`
  id=27, plus a `gen.py` check.
- **Category.** Feature, swarm executability.

**Rationale.**
- §60.3 budgets 419–698 kLOC over 71 crates, and Part XI has 289 beads, 21 of them epics.
- Several crates arrive as one or two beads:
  - `forl-archetype` (14–18 kLOC) is essentially BD-188;
  - the MX1 kernel of `forl-market` (12–18 kLOC for the crate) is BD-133–BD-134.
- A bead that size cannot be closed by one agent with the evidence `xtask lint close-reasons` demands (BD-022). It also
  hides the critical path inside a single node.
- The per-phase split of each crate's budget is not in the plan, so the examples are candidates to examine, not
  measured violations **[U]**.
- **Fix.** Give `loc_budget.toml` a per-phase split and lint planned kLOC per non-epic bead at generation and import
  time.

```diff
--- a/planning/plan_parts/14_partXI.md   (lands in gen_partXI/beads_a.txt id=27; gen.py runs the same check at generation)
+++ b/planning/plan_parts/14_partXI.md
@@ BD-027 @@
-| BD-027 | 1 | `xtask loc` and `registries/loc_budget.toml` (§60.8) | BD-023 | Rows `{planned, ceiling = 1.15 × planned, charter}`; warn at 80%; `BUDGET-AMEND` record required at 100%; merges blocked at the ceiling except net-negative changes; vv + xtask ≤ 15% of workspace LOC (G-VV-RGR-09). Liveness: a planted overrun at each threshold behaves as specified. | gate |
+| BD-027 | 1 | `xtask loc` and `registries/loc_budget.toml` (§60.8); bead-size lint | BD-023 | Rows `{planned, by_phase, ceiling = 1.15 × planned, charter}`; warn at 80%; `BUDGET-AMEND` record required at 100%; merges blocked at the ceiling except net-negative changes; vv + xtask ≤ 15% of workspace LOC (G-VV-RGR-09). **Bead size:** for each crate and phase, `by_phase` kLOC ÷ the non-epic beads that own the crate in that phase ≤ 3 (DESIGN default); BD-036 refuses to import a WP that breaks it until the bead is split (first candidates: BD-188, BD-133). Liveness: a planted overrun at each threshold behaves as specified; a planted 12 kLOC single-bead crate fails the size lint. | gate |
```

### R2-cc_3-21 · medium · consistency: BD-086 contradicts §65.4 lint 6

- **Target.** `14_partXI.md` BD-086 «Every gate named in this Part has a claim row». Lands in `gen_partXI/beads_a.txt`
  id=86.
- **Category.** Consistency.

**Rationale.**
- §65.4 lint 6 says: "Rows enter only with the milestone crate they verify. No speculative M6 rows at M0 (B7 amendment
  A1)".
- BD-086 (M0) requires a claim row for "every gate named in this Part", which includes the M3–M6 gates. The M0 bead
  would mint exactly the rows the lint forbids.
- **Fix.** Scope it by phase.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ BD-086 @@
-| BD-086 | 0 | `forl-vv` with `vv-m0`; `VvClaimRow`; `forl-claims.json` skeleton (§65) | BD-023, BD-031 | Every gate named in this Part has a claim row with owner, planted defect and honest control; the crate builds only the M0 feature set. | gate |
+| BD-086 | 0 | `forl-vv` with `vv-m0`; `VvClaimRow`; `forl-claims.json` skeleton (§65); `registries/gates.toml` | BD-023, BD-031 | Every gate whose phase is ≤ M0 has a claim row with owner, planted defect and honest control; later rows enter with their milestone crate (§65.4 lint 6), each added by that phase's `vv-mN` bead. `registries/gates.toml` lists every §66 id with phase and kind, for L-GATE (R2-cc_3-01). The crate builds only the M0 feature set. Liveness: a planted M3 claim row at M0 fails lint 6. | gate |
```

### R2-cc_3-22 · medium · correctness: the licence rider is on every suite pin, not only asupersync

- **Targets.** `12_partIX.md` §58.2 «| Licence `LicenseRef-MIT-OpenAI-Anthropic-Rider` |» and `13_partX.md` §69.2 «|
  OPEN-OWN-05 |».
- **Category.** Correctness, owner framing.

**Rationale.**
- The plan cites the rider for asupersync alone (`Cargo.toml` at v0.7.0). The `LICENSE` file of every suite repo FORL
  consumes opens with "MIT License (with OpenAI/Anthropic Rider)". Verified read-only, the first line of `LICENSE` in:
  asupersync, frankensqlite, fastmcp_rust, frankensim, franken_accounting, franken_mining, frankenscipy,
  franken_networkx, frankentui and frankensearch.
- The rider's text also states that "any distribution of the Software or any Derivative Works must include this rider
  provision unmodified". That bears on FORL's own licence choice.
- OPEN-OWN-05 asks counsel only about "hosted LLM agents calling `forl-mcp`". Counsel's question should cover the whole
  pinned suite and FORL's own licence, so one ruling answers it once.
- No legal conclusion is drawn here.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §58.2 @@
-| Licence `LicenseRef-MIT-OpenAI-Anthropic-Rider` | `Cargo.toml` | OPEN-OWN-05 (§63.9) |
+| Licence `LicenseRef-MIT-OpenAI-Anthropic-Rider` (the same rider heads `LICENSE` in every pinned suite repo: frankensqlite, fastmcp_rust, frankensim, franken_accounting, franken_mining, frankenscipy, franken_networkx, frankentui, frankensearch) | `Cargo.toml`; each repo's `LICENSE` | OPEN-OWN-05 (§63.9), which covers the whole suite and FORL's own licence |
```

```diff
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §69.2 @@
-| OPEN-OWN-05 | — | Licence rider for hosted LLM agents calling `forl-mcp` | clear; internal only | internal evaluation only | counsel (mining RISK-17) | external or hosted-agent access to `forl-mcp` and the arena |
+| OPEN-OWN-05 | — | Licence rider (MIT with the OpenAI/Anthropic rider, on asupersync and every pinned suite repo): hosted LLM agents calling `forl-mcp`, and FORL's own licence as a derivative work (the rider requires distributions to carry it unmodified) | clear; internal only | internal evaluation only; FORL is not distributed until ruled | counsel (mining RISK-17) | external or hosted-agent access to `forl-mcp` and the arena; any distribution of FORL code |
```

---

## Low

### R2-cc_3-23 · low · consistency: §71.2 rule 4 says "bets to §68"; bets live in §3 (and §67.4)

- **Target.** `14_partXI.md` §71.2 rule 4. Lands in `gen_partXI/tmpl.md`.
- **Rationale.** §68 is "Risks and the pre-mortem". The BET register is §3, "Bets with falsifiers", and §67.4 holds the
  bets that act as kills. This is already folded into R2-cc_3-01's rewrite of rule 4; the standalone diff is for use if
  -01 is rejected.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §71.2 rule 4 @@
-4. Gates resolve to §66 plus its explicit delegation of the G-VV tier gates to §64.5; kills to §67, bets to §68,
+4. Gates resolve to §66 plus its explicit delegation of the G-VV tier gates to §64.5; kills to §67, bets to §3 (§67.4),
```

### R2-cc_3-24 · low · consistency: §70.4 cites §25.8 for the ≈ 473 derivation; it is in §24.9

- **Target.** `14_partXI.md` §70.4 «§25.8 derives that the hourly fork clause implies ≈ 473». Lands in
  `gen_partXI/tmpl.md` line 122.
- **Rationale.** The derivation ("resolution only above about 473 refinery-years per core-hour. That is 64 × 720 steps
  over 40 core-seconds") is in §24.9 `WhatIfWorld`. §25.8 does not mention 473. §66.4's G-SP-03 split note also cites
  §24.9.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ §70.4 @@
-predicate runs on the Day clock by default: §25.8 derives that the hourly fork clause implies ≈ 473 refinery-years per
+predicate runs on the Day clock by default: §24.9 (and §66.4) derive that the hourly fork clause implies ≈ 473 refinery-years per
```

### R2-cc_3-25 · low · consistency: §62.6 says `catalog`; the receipt field is `catalogue`

- **Target.** `12_partIX.md` §62.6 «`stack_lock` or `catalog` differs».
- **Rationale.** Everywhere else §62 spells the field `catalogue`: "Resolve the receipt's `stack_lock`, `catalogue` and
  `calendars`", and the receipt row "stack lock and catalogue". An implementing agent grepping the schema would miss
  this check.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §62.6 @@
-- Every `WorkRequest` ends in a `CheckedReceipt` (B3 §2.3). A request whose `stack_lock` or `catalog` differs from
+- Every `WorkRequest` ends in a `CheckedReceipt` (B3 §2.3). A request whose `stack_lock` or `catalogue` differs from
```

### R2-cc_3-26 · low · consistency: §57.9 G-TIME-01 restates same-tick tests and asks for a 300-year span on a ±292.27-year type

- **Target.** `12_partIX.md` §57.9 «G-TIME-01 (M0)».
- **Rationale.**
  - §66.9's G-TIME-01 row says "Same-tick precedence is G-CLK-ORDER's, not restated (FE-05)", while §57.9 still lists
    "Same-tick precedence tests (FE-05)".
  - "Calendar round trips … over 300 years" fits `SimTimeNs(i64)` (±292.27 years, §57) only if the span is centred on
    the world epoch. Say so, so the test fixture does not start at the epoch and overflow.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §57.9 @@
 - **G-TIME-01 (M0).**
-  - Calendar round trips `PeriodCode → [start, end) → PeriodCode` over 300 years.
+  - Calendar round trips `PeriodCode → [start, end) → PeriodCode` over a 300-year span centred on the world epoch
+    (±150 years; `SimTimeNs` covers ±292.27).
   - Refusal tests for a non-integral `ClockDecl`.
-  - Same-tick precedence tests (FE-05).
+  - Same-tick precedence is G-CLK-ORDER's (§25.9), not restated (FE-05).
```

### R2-cc_3-27 · low · clarity: KILL-RT-01's "one cycle" is undefined

- **Targets.** `12_partIX.md` §58.8 «| KILL-RT-01 |» and `13_partX.md` §67 «| KILL-RT-01 | §58.8 |».
- **Rationale.** "Not fixed within one cycle" has no unit: a sprint, a milestone or a CI cycle. A swarm cannot evaluate
  the trigger. Bind it to something the plan measures.

```diff
--- a/planning/plan_parts/12_partIX.md
+++ b/planning/plan_parts/12_partIX.md
@@ §58.8 @@
-| KILL-RT-01 | A drain or cancel-commit failure that is not fixed within one cycle | the affected path is serialized (B3 §2.2 fallback), with terminal task and lease counts and effect receipts required before it reopens |
+| KILL-RT-01 | A drain or cancel-commit failure whose reproducer seed is still failing 14 days after it was filed, or at the next phase exit, whichever comes first | the affected path is serialized (B3 §2.2 fallback), with terminal task and lease counts and effect receipts required before it reopens |
--- a/planning/plan_parts/13_partX.md
+++ b/planning/plan_parts/13_partX.md
@@ §67 @@
-| KILL-RT-01 | §58.8 | a drain or cancel-commit failure not fixed within one cycle | the path is serialized, with terminal task/lease counts and effect receipts before it reopens |
+| KILL-RT-01 | §58.8 | a drain or cancel-commit failure whose reproducer seed still fails 14 days after filing, or at the next phase exit | the path is serialized, with terminal task/lease counts and effect receipts before it reopens |
```

The 14 days match §70.2 rule 2's 14-day BET-18 window, which is a DESIGN default.

---

## Verified sibling facts used in this review (read-only)

asupersync `v0.7.0` = `d6364ac476b51b5dea9abeb10d7897d96ac8fba3` (the current HEAD is `22b64e62`, which is irrelevant
because FORL pins the tag).

**§58.2 citations, all confirmed at the tag:**
- `budget.rs:177` `pub struct Budget`;
- `cap.rs:85` `CapSet`, `:99` `All`, `:102` `None`;
- `cx.rs:1573` `restrict`, `:2686` `budget`, `:2949` `checkpoint`, `:3287` `now`, `:3856` `random_u64`;
- `scoped_cpu.rs:173` `CpuCx`, `:339` `scoped_cpu`;
- `builder.rs:5242` `drain_root_region`, `:5266` `shutdown_drained`;
- `cancel.rs:264` `CancelKind`;
- `io_gate.rs:8/:20/:50` `[ASUP-E009]`;
- `lab/runtime.rs:2610/:2658/:3355/:3665/:6321`;
- `lab/config.rs:125/:130/:135/:147/:152/:167`;
- `Cargo.toml:336` `sqlite = ["dep:rusqlite", "dep:sqlparser"]`;
- `README.md` lists the 12 runtime-fed oracles.

**New facts used in R2-cc_3-02 and R2-cc_3-13:**
- `Cargo.toml:505` `getrandom = "0.4"` (non-optional; the lock has 0.4.3);
- `util/entropy.rs:17, :102-108, :135, :327-405`;
- `runtime/state.rs:3299` (default `OsEntropy`);
- `runtime/builder.rs:4122` (`with_entropy_source`);
- `cx.rs:3878` (`random_bytes`);
- `lab/runtime.rs:2520` (`DetEntropy`);
- `lab/explorer.rs:110, :302, :529, :809` (`ExplorerConfig`, `ExplorationReport`, `ScheduleExplorer`, `DporExplorer`);
- `lab/` also contains `replay_minimization.rs` and `schedule_minimizer.rs`.

**Licences:** the first line of `LICENSE` in the ten suite repos listed in R2-cc_3-22.

**frankensearch** `Cargo.toml:186` `ed25519-dalek = "=3.0.0"` (commit `8de81f7f`, which uses asupersync 0.6.2). The
asupersync tag's own lock carries `ed25519-dalek` 2.2.0 transitively.

PASS REVIEW DONE reviews/R2_cc_3.md
