# Round 1 plan review — cod_1

**Verdict** Part XI is not dependency-closed for a fresh implementing agent. I checked the 279 source rows and the 630 declared edges against the Part XI source and used the assembled plan for §66 and §60.9 lookups, following the plan's references to §64.5 and §§67–69. All 279 bead IDs are unique and all edge targets resolve. There are eight roots, zero cycles, zero later-phase edges in the declared graph, and no blank acceptance cells. The longest declared chain is 38 beads. The reduced WP prerequisite column matches the graph induced from the declared edges.

M1's exit implicitly needs confirmation and fork/seal capabilities that arrive later or have no M1 producer. WK0 and M6 lack complete exit producers. Default paths need explicit dispositions for external and owner-held evidence. Proposed graph changes should regenerate counts, WP prerequisites and exit inventories.

## R1-cod_1-01 — Make F-TOOL a selectable prerequisite rather than a dead-end receipt

**Target** `planning/plan_parts/14_partXI.md` §70.4 and §72.7, “A failure opens BD-040”  
**Category** architecture  
**Severity** critical

BD-028 currently accepts only a successful leaf build. A failure is supposed to activate BD-040, which is blocked by BD-028. Even if BD-040 runs, BD-043 depends on the direct-path admission and insists on importing fs-qty. §59.2 and §66.2 promise a usable worker path. The earliest identity/hash dependency also needs its own usable receipt since §59.2 does not specify a hash fallback.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -110,1 +110,1 @@
-| Kills → fallbacks | KILL-M0-1: blind < 80%, or two reviewers see no lift → public delivery narrows to fixtures; skip public UI; go to M1 gym and pilot outreach. 80–< 90% → repair and retest, or a scoped transition (FE-04). F-SPD: spike < 30 after one optimization cycle → 60-bin basis and 4-hourly step, claims needing 300 unclaimed (BD-095). BET-06 falsifier (median or mean > 100 ms per solve; 365 solves > 36.5 s) → dual simplex pulled forward (FE-18). INT-FS-001 fails → F-TOOL (BD-040) |
+| Kills → fallbacks | KILL-M0-1: blind < 80%, or two reviewers see no lift → public delivery narrows to fixtures; skip public UI; go to M1 gym and pilot outreach. 80–< 90% → repair and retest, or a scoped transition (FE-04). F-SPD: spike < 30 after one optimization cycle → 60-bin basis and 4-hourly step, claims needing 300 unclaimed (BD-095). BET-06 falsifier (median or mean > 100 ms per solve; 365 solves > 36.5 s) → dual simplex pulled forward (FE-18). BD-028 records a failed leaf build → F-TOOL (BD-040) |
@@ -302,1 +302,1 @@
-| WP-WK0-02 | Workspace skeleton and Piperack foundations | Piperack, Crosscheck | WK0 | forl-types, forl-registry, forl-runtime, forl-store, forl-src, xtask | WK0-01 | G-WS-01, INT-FS-001 | BD-021–BD-038 (18) |
+| WP-WK0-02 | Workspace skeleton and Piperack foundations | Piperack, Crosscheck | WK0 | forl-types, forl-registry, forl-runtime, forl-store, forl-src, xtask | WK0-01 | G-WS-01, BD-028 leaf-closure receipt | BD-021–BD-038 (18) |
@@ -506,1 +506,1 @@
-Owner crates: forl-types, forl-registry, forl-runtime, forl-store, forl-src, xtask. Gates: G-WS-01, INT-FS-001.
+Owner crates: forl-types, forl-registry, forl-runtime, forl-store, forl-src, xtask. Gates: G-WS-01, BD-028 leaf-closure receipt.
@@ -518,1 +518,1 @@
-| BD-028 | 0 | INT-FS-001: FrankenSim leaf build and test closure on `nightly-2026-08-31` | BD-021 | Builds and tests `fs-blake3`, `fs-math`, `fs-qty`, `fs-evidence`, `fs-ivl`, `fs-matdb`, `fs-thermochem` and the `fs-vvreg` dev pins at the candidate FS revision on both ISAs [U until run] (FE-08). The receipt binds the FS revision (f2cc89fb85 or an explicitly chosen later one) and lists the direct deps `fs-blake3`, `fs-math`, `fs-ivl`. A failure opens BD-040, never a patch to FS (ADR-022). | receipt e2e |
+| BD-028 | 0 | FS leaf-closure receipt: FrankenSim leaf build and test closure on `nightly-2026-08-31` | BD-021 | Builds and tests `fs-blake3`, `fs-math`, `fs-qty`, `fs-evidence`, `fs-ivl`, `fs-matdb`, `fs-thermochem` and the `fs-vvreg` dev pins at the candidate FS revision on both ISAs [U until run] (FE-08). The receipt binds the FS revision (f2cc89fb85 or an explicitly chosen later one) and lists the direct deps `fs-blake3`, `fs-math`, `fs-ivl`. Close on a reproducible Pass or Fail receipt. Fail activates BD-040 (ADR-022). Record whether the pinned hash leaf works in the core separately. | receipt e2e |
@@ -519,1 +519,1 @@
-| BD-029 | 0 | `forl-types`: ID newtypes, canonical codec, `Digest32`, strict-string IDs | BD-028 | `Digest32` over pinned `fs-blake3`; official BLAKE3 test vectors pass; golden codec vectors are identical on both ISAs; an ID parsed from a float-coerced cell refuses 511 (exit 5). No IO in the crate (L-2). | e2e refusal |
+| BD-029 | 0 | `forl-types`: ID newtypes, canonical codec, `Digest32`, strict-string IDs | BD-028 | `Digest32` over pinned `fs-blake3`; official BLAKE3 test vectors pass; golden codec vectors are identical on both ISAs; an ID parsed from a float-coerced cell refuses 511 (exit 5). No IO in the crate (L-2). A failed core hash-leaf receipt keeps this slice pending until an admissible pin passes the same two-ISA vectors. | e2e refusal |
@@ -537,1 +537,1 @@
-| BD-039 | 0 | G-SUB-RESOLVE and INT-AS-001: admit the toolchain, the FS revision and one asupersync id | BD-028, BD-025, BD-026 | Receipt binds `nightly-2026-08-31`, the FS revision and every path by which `fs-qty` is compiled (FE-30). Liveness: a second asupersync source fails INT-AS-001; a lockfile diff adding an `fs-qty` path re-opens the gate; the honest tree passes on both ISAs. | receipt gate |
+| BD-039 | 0 | G-SUB-RESOLVE and INT-AS-001: admit the toolchain, the FS revision and one asupersync id | BD-028, BD-025, BD-026 | Receipt binds `nightly-2026-08-31`, the FS revision and every path by which `fs-qty` is compiled (FE-30). Liveness: a second asupersync source fails INT-AS-001; a lockfile diff adding an `fs-qty` path re-opens the gate; the direct candidate gets a two-ISA Pass or Fail. BD-042 owns the final selection after BD-040 is dispositioned. | receipt gate |
@@ -538,1 +538,1 @@
-| BD-040 | 1 | F-TOOL fallback: FS leaves behind `forl-fsim-worker` on FrankenSim's own nightly (FE-08) *(conditional: INT-FS-001-fails)* | BD-028 | Opened only if BD-028 fails; otherwise closed as not-triggered citing its receipt. Slices (a) FORL dimension algebra parity-tested against `fs-qty` in the worker, (b) verified pack bytes over `forl-wire`, (c) whole PT/PH/flash requests, (d) FORL i128 closure with worker reaction certificates (§59.2). | receipt |
+| BD-040 | 1 | F-TOOL fallback: FS leaves behind `forl-fsim-worker` on FrankenSim's own nightly (FE-08) *(conditional: leaf-closure-failed)* | BD-028 | Opened only if BD-028 fails; otherwise closed as not-triggered citing its receipt. Bootstrap the worker with a byte-level contract fixture using §59.2, then bind its production framing in BD-099 after BD-045. Test all four slices as follows: (a) FORL dimension algebra parity-tested against `fs-qty` in the worker, (b) verified pack bytes over `forl-wire`, (c) whole PT/PH/flash requests, (d) FORL i128 closure with worker reaction certificates (§59.2). | receipt |
@@ -540,1 +540,1 @@
-| BD-042 | 1 | G-RT-01: K kernels are Cx-free; `scoped_cpu` semantics proven | BD-039, BD-033 | `check-caps` (L-3) finds no asupersync in any K closure (stricter than mining, FE-02); a K kernel called from E through `scoped_cpu` cancels at a step boundary under LabRuntime. Liveness: a planted K crate importing `Cx` fails. | gate |
+| BD-042 | 1 | G-RT-01: K kernels are Cx-free; `scoped_cpu` semantics proven | BD-039, BD-033, BD-040 | `check-caps` (L-3) finds no asupersync in any K closure (stricter than mining, FE-02); a K kernel called from E through `scoped_cpu` cancels at a step boundary under LabRuntime. Liveness: a planted K crate importing `Cx` fails. Record the selected direct or F-TOOL core closure and admitted slices, tested on both ISAs. Keep the failed direct receipt on a fallback exit. | gate |
@@ -548,1 +548,1 @@
-| BD-043 | 0 | `forl-qty`: `Quantity<Dim,Basis>`, five volume axes, `Amount<U>`, `ElementVec`, money (§57) | BD-039, BD-030 | Sole importer of `fs-qty` (L-4); volume axes never defaulted; money in integer minor units with rational prices. Tests: the API-gravity non-additivity example (§57.6) passes; mixing bases without a card refuses; lint L-6 finds no bare f64 money in K/E signatures (INV-QTY-05). | e2e refusal |
+| BD-043 | 0 | `forl-qty`: `Quantity<Dim,Basis>`, five volume axes, `Amount<U>`, `ElementVec`, money (§57) | BD-042, BD-030 | Direct path: sole importer of `fs-qty` (L-4). F-TOOL path: local dimension algebra passes the worker parity vectors; volume axes never defaulted; money in integer minor units with rational prices. Tests: the API-gravity non-additivity example (§57.6) passes; mixing bases without a card refuses; lint L-6 finds no bare f64 money in K/E signatures (INV-QTY-05). | e2e refusal |
@@ -653,1 +653,1 @@
-| BD-094 | 0 | Spike A: end-to-end L1 GATE-SP-03 half-day spike | BD-039 | Real flash, tears, allocation, observation and logs; reports refinery-years per core-hour (rate predicate) and 64 × 30-day forks on 8 cores (fork predicate, on the Day clock by default; §25.8) separately. ≥ 300 holds the claim; 30–300 plans on the interim 100; < 30 after one optimization cycle opens BD-095. | perf receipt |
+| BD-094 | 0 | Spike A: end-to-end L1 GATE-SP-03 half-day spike | BD-042 | Real flash, tears, allocation, observation and logs; reports refinery-years per core-hour (rate predicate) and 64 × 30-day forks on 8 cores (fork predicate, on the Day clock by default; §25.8) separately. ≥ 300 holds the claim; 30–300 plans on the interim 100; < 30 after one optimization cycle opens BD-095. | perf receipt |
@@ -665,1 +665,1 @@
-| BD-098 | 0 | `forl-matdb` catalogue manifest, no assay in the M0 slice (FE-02) | BD-034, BD-039 | Wrong catalogue → 513 (exit 6); right catalogue with wrong bytes → 505; missing → 506; any pack emission refuses 914 until OPEN-OWN-02. | e2e refusal |
+| BD-098 | 0 | `forl-matdb` catalogue manifest, no assay in the M0 slice (FE-02) | BD-034, BD-042 | Wrong catalogue → 513 (exit 6); right catalogue with wrong bytes → 505; missing → 506; any pack emission refuses 914 until OPEN-OWN-02. | e2e refusal |
@@ -666,1 +666,1 @@
-| BD-099 | 1 | `forl-fsim-worker` parity island (FS nightly; sibling asupersync patch) | BD-045, BD-039 | Worker receipt records the sibling asupersync commit at build time; talks to the core only by `forl-wire` frames. | receipt |
+| BD-099 | 1 | `forl-fsim-worker` parity island (FS nightly; sibling asupersync patch) | BD-045, BD-042 | Worker receipt records the sibling asupersync commit at build time; talks to the core only by `forl-wire` frames. | receipt |
```

## R1-cod_1-02 — Give the M1 flagship a runnable confirmation lane

**Target** `planning/plan_parts/14_partXI.md` §72.7, “re-register it on fresh confirmation draws”  
**Category** architecture  
**Severity** critical

BD-186 and §66.4 require fresh confirmation draws before M1 exit. BD-183 is a dev lane and the first bead producing disjoint server-held confirmation blocks is BD-214 in M2. G-Q001 also needs the §66.4 controls and family evidence in its own measured record.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -833,1 +833,1 @@
-| BD-183 | 0 | `forl-arena` dev lane: battery server, sealed key, private board | BD-159, BD-163, BD-166, BD-131, BD-034 | A mutated battery refuses 709; confirmation without precommit refuses 705; leaderboard entries carry `BatteryId` and determinism class. | study seal |
+| BD-183 | 0 | `forl-arena` dev lane and sealed M1 confirmation slice | BD-159, BD-163, BD-166, BD-131, BD-034 | Keep the dev and confirmation blocks fresh, disjoint and server-held. A mutated battery refuses 709, confirmation without precommit refuses 705, and block reuse refuses 717. Record seals, `DesignId`, `BatteryId` and host scope. | study seal |
@@ -836,1 +836,1 @@
-| BD-186 | 0 | KILL-PAIR decision on the first claim | BD-185 | If the lever is not powered at the declared MDE, raise the MDE and re-register it on fresh confirmation draws (FE-04); record either outcome. | study |
+| BD-186 | 0 | KILL-GYM-PAIR decision and flagship re-registration | BD-185, BD-175 | Apply §67.2's named-contrast variance test (< 20×). Record the measured ratio and feasible MDE. Re-register a changed MDE and run it on a fresh confirmation block from BD-183. | study |
@@ -837,1 +837,1 @@
-| BD-187 | 0 | G-Q001 (GATE-Q001), the M1 exit claim | BD-185, BD-186, BD-174, BD-168 | α = .01, power .90, ≥ 3 IMP-1 families, a negative control, two-half report; when fewer than three families can be powered, the separately declared narrowed exit applies (FE-04, DR-11). | study gate |
+| BD-187 | 0 | G-Q001, the M1 exit claim | BD-185, BD-186, BD-174, BD-168 | Apply §66.4 to the frozen study and its disjoint family clusters. Record all controls, B7's failed family, the evidence digests and the two result halves. Demonstrate α = .01 and power .90 across ≥ 3 named IMP-1 families, or on ≥ 1 named family under the separately declared narrowed exit. Zero qualified families leaves this gate open. | study gate |
@@ -903,1 +903,1 @@
-| BD-214 | 0 | `forl-arena` `confirmation`: fresh, disjoint, server-held blocks; α-spending | BD-183, BD-184 | Confirmation seeds never appear in scenario metadata; a reused block is refused; `DesignId` and `BatteryId` recorded per block (FE-05). | study seal |
+| BD-214 | 0 | `forl-arena` `confirmation`: extend the sealed M1 slice to the adaptive promotion lane with α-spending | BD-183, BD-184 | Confirmation seeds never appear in scenario metadata; a reused block is refused; `DesignId` and `BatteryId` recorded per block (FE-05). | study seal |
```

## R1-cod_1-03 — Schedule an M1 fork engine and exercise the M1 RPC seal

**Target** `planning/plan_parts/14_partXI.md` §72.7, “G-SP-03 on the production M1 world”  
**Category** architecture  
**Severity** critical

§66.4 requires Day-clock forks and hidden-state twin histories across RPC, while BD-153 lacks a fork implementation prerequisite and BD-151 only compiles the seal. BD-224 first builds the M2 WhatIfWorld projection. Part V §24.2 names separate M1 gym and M2 what-if arms. Test the M1 gym port before its release and repeat the projection test when the M2 surface arrives.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -778,1 +778,1 @@
-| BD-151 | 0 | G-SP-05 seal | BD-142, BD-144 | INV-SP-04 `compile_fail` tests; seed root held server-side. Liveness: a planted truth read from actor code fails to compile. | seal gate |
+| BD-151 | 0 | G-SP-05 seal | BD-142, BD-144 | INV-SP-04 `compile_fail` tests and the M1 G-SR-TWIN arm on the actual gym `ActorPort` RPC. Histories differing only in sealed state produce identical actor transcript bytes. A planted truth read fails to compile and a planted transcript leak fails the twin test. | seal gate |
@@ -780,1 +780,1 @@
-| BD-153 | 0 | G-SP-03 on the production M1 world (rate and fork predicates) | BD-149, BD-094 | Reports both predicates against the held claim (≥ 300; 64 forks ≤ 5 s on 8 cores) and the interim budget 100; F-SPD state carried from BD-095. | perf gate |
+| BD-153 | 0 | G-SP-03 on the production M1 world (rate and fork predicates) | BD-149, BD-151, BD-094, BD-095 | Implement and exercise the minimum Day-clock fork engine on the sealed M1 world. Report G-SP-03a and G-SP-03b separately per §66.4, including event zoom, CRN pairing and over-budget refusal. Consume BD-095's outcome. Keep original rate and fork claims pending where their predicates fail. | perf gate |
@@ -921,1 +921,1 @@
-| BD-224 | 1 | `forl-whatif`: `WhatIfWorld` over Actor channels and an actor-safe planner document (FE-02) | BD-149, BD-147, BD-200 | `compile_fail` import test plus hidden-state twin-history tests across the RPC projection; outside validity → 407. | seal refusal |
+| BD-224 | 1 | `forl-whatif`: `WhatIfWorld` over Actor channels and an actor-safe planner document (FE-02) | BD-153, BD-147, BD-200 | `compile_fail` import test plus the M2 G-SR-TWIN arm across the full what-if RPC projection, consuming the fork engine from BD-153; outside validity → 407. | seal refusal |
```

## R1-cod_1-04 — Separate the M2 delivery exit from the pilot and spending verdicts

**Target** `planning/plan_parts/14_partXI.md` §70.2 and §72.7, “plus BD-235 when a pilot is signed”  
**Category** correctness  
**Severity** critical

The title and acceptance of BD-242 require the pilot by implication, despite FE-04 and its declared dependencies. §66.8 calls for a pre-spend decision if neither branch shows reuse. BD-241 currently substitutes the RL kill for a failed adoption gate, although §67.2 defines the RL kill on an equal-compute Ops comparison. A pending pilot should never block the public exit, and a lack of observed external use must never look like program admission.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -157,1 +157,1 @@
-| Kills → fallbacks | KILL-GYM-RLREF (adoption < 2, or RL fails to beat the LP-plus-scripted null) → deterministic LP and DecisionCard engine primary; RL moves to the annex |
+| Kills → fallbacks | KILL-GYM-RLREF per §67.2 → deterministic LP and DecisionCard engine primary; RL moves to the annex |
@@ -456,2 +456,1 @@
-The longest chain runs through the public branch (G-Q001 → private board → adoption → M2 exit). With no adoption the
-adoption bead still closes, carrying the KILL-GYM-RLREF record, so the chain does not stall on an outside party.
+The public chain ends at BD-242. A negative adoption readout supplies evidence for the §66.8 spending decision. Releasing M3 under a reduced program requires the re-scope ADR.
@@ -954,1 +953,1 @@
-| BD-241 | 2 | G-M2PUB-USE and the KILL-GYM-RLREF decision *(exempt: outreach)* | BD-240, BD-191 | ≥ 2 external analysts, acquirers or small refiners adopt (recorded by role); adoption < 2, or RL failing to beat the LP-plus-scripted null, fires KILL-GYM-RLREF (deterministic engine primary). | human gate |
+| BD-241 | 2 | G-M2PUB-USE and separate RL evaluation *(exempt: outreach)* | BD-240, BD-191 | At the declared adoption readout record distinct qualifying adopters by role and evidence digest. G-M2PUB-USE passes at ≥ 2. Separately evaluate KILL-GYM-RLREF on an equal-compute Ops season against BL-LP at its declared margin (§67.2). If the comparison is unavailable, leave the RL claim pending. | human gate |
@@ -962,1 +961,1 @@
-| BD-242 | 0 | M2 exit review (M2-PUBLIC; plus BD-235 when a pilot is signed) | BD-213, BD-239, BD-236, BD-237, BD-240, BD-241, BD-216, BD-215, BD-217, BD-223, BD-224, BD-225, BD-222, BD-221 | Records for every M2 row of §70.6–§70.7; watch list; WIP; owner packet. M3 epics split into beads. | gate human wip |
+| BD-242 | 0 | M2-PUBLIC exit and §66.8 pre-spend decision | BD-213, BD-239, BD-236, BD-237, BD-240, BD-241, BD-216, BD-215, BD-217, BD-223, BD-225, BD-222, BD-221, BD-226, BD-227 | Record public and shared verdicts, the watch list, WIP and owner-packet status. Close public delivery on its required evidence and scoped dispositions. Separately record either qualifying G-M2P-PROG or G-M2PUB-USE evidence available at review, or the §66.8 re-scope ADR before releasing M3 spending. BD-235 remains an independent pilot exit. Split M3 epics against the admitted scope. | gate human wip |
```

## R1-cod_1-05 — Resolve the prospective-quarter clock before it blocks M5

**Target** `planning/plan_parts/14_partXI.md` §70.14 and §72.7, “the M4 exit records the shortfall”  
**Category** correctness  
**Severity** critical

BD-265 is a hard dependency of BD-268 and cannot close before 24 prospective quarters resolve. Merely recording the shortfall at M4 exit is impossible with that edge. The existing calendar gives roughly eight distinct quarters and §66.6 names the uncalibrated fallback. Request a scoped-exit ADR explicitly. This changes delivery sequencing while retaining the calibration predicate and dates as staffing estimates.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -244,4 +244,1 @@
-**Derived check on G-M4-CALIB.** With ADR-018's calendar, M4 ends about 24 months after M0 starts. Forecasts first
-registered in WK0 can have resolved at most about 8 quarters by then (24 months ÷ 3). The gate's ≥ 24 resolved
-quarters cannot be met prospectively at M4. Under OPEN-DEL-04 the gate stays open and the M4 exit records the
-shortfall; hindcast quarters are never counted as prospective.
+**Derived check on G-M4-CALIB.** The staffing calendar yields roughly eight distinct prospective quarters by M4. Forecasts on the same calendar quarter do not increase that count. At M4 review, record the shortfall. An owner ADR may authorize a scoped M4 exit with forecasts still marked `uncalibrated`. In its absence the full exit waits for the gate.
@@ -270,1 +267,1 @@
-| OPEN-DEL-04 | G-M4-CALIB needs ≥ 24 resolved quarters, which cannot be prospective by M4 (§70.14) | count prospective quarters only; the gate stays open and the shortfall is recorded at M4 exit |
+| OPEN-DEL-04 | Can M4 exit with prospective calibration pending? | Hold the full exit. A scoped-exit ADR can release M5 while G-M4-CALIB stays open and the prospective-only denominator is preserved. |
@@ -1037,1 +1034,1 @@
-| BD-265 | 3 | G-M4-CALIB on prospective quarters only (OPEN-DEL-04) | BD-132, BD-239 | 80% coverage in [0.72, 0.88] over ≥ 24 resolved quarters; until 24 prospective quarters resolve, the gate stays open and the shortfall is recorded. | forecast gate |
+| BD-265 | 3 | G-M4-CALIB readout and prospective follow-up (OPEN-DEL-04) | BD-132 | Record distinct resolved prospective quarters and coverage. Pass only with ≥ 24 quarters and 80% coverage in [0.72, 0.88]. With a shortfall or coverage miss, retain `uncalibrated` and record the next review trigger and the open qualification work. | forecast gate |
@@ -1054,1 +1051,1 @@
-| BD-268 | 1 | M4 exit review | BD-259, BD-262, BD-263, BD-264, BD-265, BD-267, BD-261 | Records for every M4 row of §70.9; M5 epics split into beads. | gate human wip |
+| BD-268 | 1 | M4 exit review | BD-259, BD-262, BD-263, BD-264, BD-265, BD-267, BD-261 | Records for every required M4 item in §70.9. G-M4-CALIB requires a Pass or an owner ADR authorizing the uncalibrated scoped exit. Split M5 epics only after the applicable exit verdict. | gate human wip |
```

## R1-cod_1-06 — Require OPEN-OWN-18 at the durable C0 boundary

**Target** `planning/plan_parts/14_partXI.md` §70.2 and §72.7, “StreamState freeze ADR and the OPEN-OWN-18 ratification request”  
**Category** correctness  
**Severity** critical

BD-059 can close on a request while advertising a freeze. BD-125 can post and replay custody journals without evidence of ratification. §69 blocks the freeze, store tables with conserved columns and receipts carrying C0 ledgers. Preserve R1 ADR-017 and ADR-026 by running provisional fixture work first and using a ratification receipt at the production boundary.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -74,1 +74,1 @@
-   | OPEN-OWN-18 C0 basis | the `StreamState` freeze; durable C0 ledgers beyond fixtures | element amounts, confirmed by BD-058 |
+   | OPEN-OWN-18 C0 basis | the `StreamState` freeze, store tables with conserved columns and admitted receipts carrying C0 ledgers (§69) | provisional element amounts in isolated fixtures. BD-058 supplies the test evidence for BD-059's ratification request |
@@ -580,1 +580,1 @@
-| BD-059 | 0 | `StreamState` freeze ADR and the OPEN-OWN-18 ratification request | BD-058, BD-001 | ADR cites BD-058's receipt; DR-01 is RESOLVED-pending-owner-ratification (FE-31). Until ratified, durable C0 ledgers beyond fixtures stay blocked (§70.2). After freeze, any schema change needs the store's migration lock. | human gate |
+| BD-059 | 0 | OPEN-OWN-18 ratification request and C0 freeze boundary | BD-058, BD-001 | Request cites the BD-058 receipt and exercises the pre-ruling guard against schema freeze, production conserved-column tables and admitted ledger receipts. The request closes on evidence of delivery and the guard tests. Freeze or enable durable outputs only when the owner ADR and migration-lock receipt exist. | human gate |
@@ -722,1 +722,1 @@
-| BD-125 | 1 | `forl-ledger`: C0 journal and custody subledger (unscored at M1) | BD-123 | Every custody event posts balanced journal lines in integer minor units; replay of the movement ledger reproduces the journal digest. | e2e |
+| BD-125 | 1 | `forl-ledger`: C0 journal and custody subledger (unscored at M1) | BD-123, BD-059 | Fixtures post balanced journal lines in integer minor units and replay to the same digest. The production journal, conserved-column stores and ledger receipt paths require the BD-059 owner ADR and migration-lock receipt. With an absent ADR the fixture lane stays available and a production write is refused. | e2e |
```

## R1-cod_1-07 — Scope OPEN-OWN-19 to the production trust root and signature slots

**Target** `planning/plan_parts/14_partXI.md` §70.2 and §72.7, “production keys only after the ruling”  
**Category** correctness  
**Severity** high

§69 also reserves the production ceremony and the signature dependency slots of both verifiers. BD-222 is on the public exit path, yet the pilot grant BD-234 does not name a signer prerequisite. Make the public milestone discharge the rehearsal only. Any real grant, carry-over or production effect should consume the actual ruling and trust-root receipt.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -75,1 +75,1 @@
-   | OPEN-OWN-19 signer | production root keys; any real `AuthorityProof` | air-gapped signer; test keys; Ed25519 candidate |
+   | OPEN-OWN-19 signer | production human-root keys and ceremony, real authority proofs, and the production signature dependency slots in `forl-verify` and the Warrant verifier (§69) | air-gapped rehearsal with test keys and a test-only verifier; Ed25519 is a candidate |
@@ -881,1 +881,1 @@
-| BD-207 | 0 | `forl-verify`: digest chain plus recomputable C0 checks bound to a trusted scope (FE-11) | BD-034, BD-056, BD-045 | Scope: expected first and last indices, events, initial state, close witnesses. Omitted, fake and harmless-edit bundles are each caught (607) before completeness is claimed. | gate refusal |
+| BD-207 | 0 | `forl-verify`: digest chain plus recomputable C0 checks bound to a trusted scope (FE-11) | BD-034, BD-056, BD-045 | Scope: expected first and last indices, events, initial state, close witnesses. Omitted, fake and harmless-edit bundles are each caught (607) before completeness is claimed. Keep fixture signatures test-only and verify that the production signature slot stays closed until the applicable OPEN-OWN-19 ADR. | gate refusal |
@@ -919,1 +919,1 @@
-| BD-222 | 1 | `forl-signer` `ceremony`: air-gapped mint with presence (OPEN-OWN-19) | BD-083, BD-018 | Ceremony script timed against the human budget; production keys only after the ruling. | authority human |
+| BD-222 | 1 | Air-gapped signer ceremony rehearsal and OPEN-OWN-19 boundary | BD-083, BD-018 | Test keys mint only with presence, within the declared human budget. A missing custody ADR blocks production key creation, ceremony and signature-slot activation. When ruled, record the custody and algorithm ADR and the production ceremony receipt separately. | authority human |
@@ -939,1 +939,1 @@
-| BD-234 | 2 | G-WAR-05 (conditional) and BET-14a: one FORL-ledger information class through six steps (FE-13, FE-15) *(conditional: pilot-signed)* | BD-233, BD-232, BD-223 | DC-FCST or DC-DQ only: (1) n_eff ≥ n_req (59 SEV1 / 299 SEV2), zero severe errors; (2) upper 80% CI of regret ≤ δ_class; (3) calibration; (4) gym precondition; (5) approver OC curve over 200–300 salts; (6) DoA signature with SoD. 59 and 299 equal ⌈ln 0.05 / ln(1 − p)⌉ at p = 5% and 1% (derived check). | authority gate study |
+| BD-234 | 2 | G-WAR-05 (conditional) and BET-14a: one FORL-ledger information class through six steps (FE-13, FE-15) *(conditional: pilot-signed)* | BD-233, BD-232, BD-223, BD-222 | DC-FCST or DC-DQ only: (1) n_eff ≥ n_req (59 SEV1 / 299 SEV2), zero severe errors; (2) upper 80% CI of regret ≤ δ_class; (3) calibration; (4) gym precondition; (5) approver OC curve over 200–300 salts; (6) DoA signature with SoD, requiring the production ceremony receipt from BD-222. Without it, record Pending or the §66.5 A2 + P disposition. Test-key evidence cannot mint the grant. 59 and 299 equal ⌈ln 0.05 / ln(1 − p)⌉ at p = 5% and 1% (derived check). | authority gate study |
@@ -1001,1 +1001,1 @@
-| BD-257 | 3 | G-WAR-06 replay carry-over (BET-WAR-3) | BD-225, BD-242 | Carry-over validated, else full re-earn per version and E limited to sub-weekly classes. | gate authority |
+| BD-257 | 3 | G-WAR-06 replay carry-over (BET-WAR-3) | BD-225, BD-242 | Managed fixture replay tests carry-over. Real grant carry-over requires the BD-222 production trust-root receipt. Failed carry-over triggers full re-earn per version and E limited to sub-weekly classes. | gate authority |
```

## R1-cod_1-08 — Gate pack production on both naming and rights rulings

**Target** `planning/plan_parts/14_partXI.md` §70.2 and §72.7, “refining-v1 packs after OPEN-OWN-02”  
**Category** correctness  
**Severity** high

§66.6 and §69 bind G-M3-MATDB to both rulings, while BD-248 depends on delivery of the owner packet and names only the prefix. Conversely, BD-053 and BD-098 read as forbidding isolated fixture identifiers and packs, which FE-07 permits. BD-044 also conflates missing inputs with a withheld custody-grade claim. Make shared issuance and redistribution explicit boundaries.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -29,1 +29,1 @@
-| M3 | ≈ 12–18 | FA production bridge; treasury and the CFO/Controller seat; title reconciliation; continuous MX2/MX3s; `refining-v1` packs once OPEN-OWN-02 is ruled; simplex only on a measured miss; two-site W2 fixture (unscored); `ModelConditional` gating; TUI | G-M3-FA; G-M3-MATDB; G-SUB-OPT re-run; G-MKT-04; G-ACC-01; G-GYM-08; G-WAR-06 | KILL-M3-SOLVER → keep the M1 backend; KILL-FA-01 → local C0 ledger labelled "no FA certification" | BD-243–BD-259 |
+| M3 | ≈ 12–18 | FA production bridge; treasury and the CFO/Controller seat; title reconciliation; continuous MX2/MX3s; `refining-v1` packs after OPEN-OWN-02 and OPEN-OWN-04; simplex only on a measured miss; two-site W2 fixture (unscored); `ModelConditional` gating; TUI | G-M3-FA; G-M3-MATDB; G-SUB-OPT re-run; G-MKT-04; G-ACC-01; G-GYM-08; G-WAR-06 | KILL-M3-SOLVER → keep the M1 backend; KILL-FA-01 → local C0 ledger labelled "no FA certification" | BD-243–BD-259 |
@@ -70,1 +70,1 @@
-   | OPEN-OWN-02 (U08) prefix | any pack, `SpeciesId`, published crate or public release name | `forl-` in plans; nothing emitted or published (914) |
+| OPEN-OWN-02 (U08) prefix | crate publication, production pack emission, shared-store `SpeciesToken` or `PackId` minting, and the production G-M3-MATDB run | provisional internal names, read existing FS IDs, and use isolated fixture IDs and packs (§69, FE-07) |
@@ -71,1 +71,1 @@
-   | OPEN-OWN-04 (U12) licences | redistribution of derived parameters; licensed-standard tables (API MPMS 11.1, API 581, ASTM D2270/D4737) | Tier B fetched at run time; Tier C internal; user-table hooks; derived parameters internal (DR-08) |
+| OPEN-OWN-04 (U12) licences | redistribution of Tier-B bytes or derived parameters, licensed custody-grade parity, public MX1 claims and production G-M3-MATDB | Tier B fetched at run time, Tier C internal, licensed standards via user-table hooks (§69) |
@@ -166,1 +166,1 @@
-| Ships | `forl-treasury` (LIFO/LCM, RIN subledger, ASC 815 hedges, financing) and the CFO/Controller seat (FE-26); title reconciliation with distinct owners in one tank (FE-10); FA production bridge; `refining-v1` packs after OPEN-OWN-02 with G-SUB-PACK re-run at production (FE-07); dual simplex only on a measured miss (DR-05); continuous MX2 and MX3s; two-site W2 test fixture (unscored); `ModelConditional` gating; TUI; search worker; HEFA and BTX cards |
+| Ships | `forl-treasury` (LIFO/LCM, RIN subledger, ASC 815 hedges, financing) and the CFO/Controller seat (FE-26); title reconciliation with distinct owners in one tank (FE-10); FA production bridge; `refining-v1` packs after OPEN-OWN-02 and OPEN-OWN-04 with G-SUB-PACK re-run at production (FE-07); dual simplex only on a measured miss (DR-05); continuous MX2 and MX3s; two-site W2 test fixture (unscored); `ModelConditional` gating; TUI; search worker; HEFA and BTX cards |
@@ -549,1 +549,1 @@
-| BD-044 | 1 | `IdealVol60` as a non-conserved account; `VcfRuleCard` and `ShrinkageCard` (FE-01) | BD-043 | Summing `IdealVol60` as if conserved fails a typed test; standard volume comes only from a VCF plus shrinkage card; a missing licensed-table hook (API MPMS, OPEN-OWN-04) refuses 506, never a default table. | e2e refusal |
+| BD-044 | 1 | `IdealVol60` as a non-conserved account; `VcfRuleCard` and `ShrinkageCard` (FE-01) | BD-043 | Summing `IdealVol60` as if conserved fails a typed test; standard volume comes only from a VCF plus shrinkage card; a missing licensed table (API MPMS, OPEN-OWN-04) gives a `NonCustody` result and refuses custody-grade promotion with 209 per §60.9. | e2e refusal |
@@ -574,1 +574,1 @@
-| BD-053 | 2 | FORL-qualified non-formula IDs for C4+ isomers with a byte-equality collision guard (FE-07) | BD-052 | Scheme and guard tested on fixtures only: FS `C4H10` reads as n-butane, isobutane gets a FORL-qualified id; a colliding id refuses 911; emitting any id under an unratified prefix refuses 914 until OPEN-OWN-02. | e2e refusal |
+| BD-053 | 2 | FORL-qualified non-formula IDs for C4+ isomers with a byte-equality collision guard (FE-07) | BD-052 | Scheme and guard tested on fixtures only: FS `C4H10` reads as n-butane, isobutane gets a FORL-qualified id; a colliding id refuses 911; minting a FORL identifier into a shared store under an unratified prefix refuses 914 until OPEN-OWN-02. | e2e refusal |
@@ -665,1 +665,1 @@
-| BD-098 | 0 | `forl-matdb` catalogue manifest, no assay in the M0 slice (FE-02) | BD-034, BD-039 | Wrong catalogue → 513 (exit 6); right catalogue with wrong bytes → 505; missing → 506; any pack emission refuses 914 until OPEN-OWN-02. | e2e refusal |
+| BD-098 | 0 | `forl-matdb` catalogue manifest, no assay in the M0 slice (FE-02) | BD-034, BD-039 | Wrong catalogue → 513 (exit 6); right catalogue with wrong bytes → 505; missing → 506; production pack emission refuses 914 until OPEN-OWN-02. Existing FS packs and isolated fixture packs remain usable. | e2e refusal |
@@ -667,1 +667,1 @@
-| BD-100 | 1 | G-SUB-PACK on existing or isolated fixture packs (FE-07) | BD-098, BD-099 | Reads existing FS ids without a prefix ruling; duplicate ids within one bundle detected; namespace, rights, format and first-consumer acceptance are re-run at production after OPEN-OWN-02 (BD-248). | gate |
+| BD-100 | 1 | G-SUB-PACK on existing or isolated fixture packs (FE-07) | BD-098, BD-099 | Reads existing FS ids without a prefix ruling; duplicate ids within one bundle detected; namespace, rights, format and first-consumer acceptance are re-run at production after OPEN-OWN-02 and OPEN-OWN-04 (BD-248). | gate |
@@ -951,1 +951,1 @@
-| BD-238 | 2 | Fleet-wide crosswalk as a public data product (DR-10 default) | BD-188, BD-072 | PADD 1–5 and Canadian sites published as labelled data, not as qualified worlds. | e2e |
+| BD-238 | 2 | Fleet-wide crosswalk as a public data product (DR-10 default) | BD-188, BD-072 | PADD 1–5 and Canadian sites export only as rights-cleared labelled data. Test that Tier-B bytes and derived parameters stay out without OPEN-OWN-04 permission and that fixture and internal preparation still run. | e2e |
@@ -984,1 +984,1 @@
-| BD-248 | 2 | EPIC `refining-v1` packs after OPEN-OWN-02; G-SUB-PACK production re-run; G-M3-MATDB | BD-100, BD-001, BD-242 | 100% of TSV manifests compile with the pinned `xtask matdb-pack`; namespace, rights and first-consumer acceptance re-run (FE-07). | gate |
+| BD-248 | 2 | EPIC production refining-v1 packs and G-M3-MATDB after OPEN-OWN-02 and OPEN-OWN-04 | BD-100, BD-001, BD-242 | Model both owner ADR receipts as prerequisites of the emission child. With either ADR missing, run isolated fixtures and record production as Pending or outside a documented scoped exit. With both receipts, run §66.6 and G-SUB-PACK on the pinned compiler: 100% of redistribution-permitted manifests compile, 2/2 each byte-identical, rights, namespace and first consumer checked. | gate |
```

## R1-cod_1-09 — Let a solver miss trigger repair while keeping production admission closed

**Target** `planning/plan_parts/14_partXI.md` §72.7, “a miss is a measured miss for BD-249”  
**Category** correctness  
**Severity** high

BD-130 demands a latency pass before it can close, yet BD-249 depends on it and §71.2 waits until M2 exit to split the repair. BD-250 never waits for that repair. §69 also gates a production G-SUB-OPT pass on OPEN-OWN-17. Split measured suite-only results from the admission decision. A triggered repair can start early under FE-18 and FE-04, while any dependent scored claim still needs an admitted scope.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -515,1 +515,1 @@
-| BD-025 | 0 | Bans and one-id checks (`xtask check-deps`; L-5, L-10) | BD-023 | Bans per §60.5 L-5, including asupersync's `sqlite` feature, C solvers, Clarabel `sdp*` and OT write clients (INV-WAR-5); one package id per asupersync, `fnx-classes` and `fs-*` crate. Liveness: each banned crate in a fixture manifest fails with its rule id; a production manifest naming `clarabel` fails until OPEN-OWN-17 is ruled (FE-17). | gate |
+| BD-025 | 0 | Bans and one-id checks (`xtask check-deps`; L-5, L-10) | BD-023 | Bans per §60.5 L-5, including asupersync's `sqlite` feature, C solvers, Clarabel `sdp*` and OT write clients (INV-WAR-5); one package id per asupersync, `fnx-classes` and `fs-*` crate. Liveness: each banned crate in a fixture manifest fails with its rule id; a production manifest naming an unadmitted non-suite crate fails. Test both an OPEN-OWN-17 allowlisted pin and a different unadmitted crate (FE-17). | gate |
@@ -656,1 +656,1 @@
-| BD-097 | 0 | Spike verdict ADR with BET-02 and BET-06 records | BD-094, BD-096 | States measured numbers, the planning budget adopted and the solver backend for M1 (fallbacks unless OPEN-OWN-17 is ruled); KILL-SP-TRACT evaluated. | gate human |
+| BD-097 | 0 | Spike verdict ADR with BET-02 and BET-06 records | BD-094, BD-096 | States measured numbers, the planning budget adopted and the solver backend for M1 (fallbacks unless OPEN-OWN-17 is ruled); A BET-06 miss opens BD-249's first repair slice immediately, including the split work if M2 is still open. Evaluate KILL-SP-TRACT only once its M1+ predicate in §67.2 is observable. | gate human |
@@ -734,1 +734,1 @@
-| BD-130 | 0 | G-SUB-OPT (alias G-OPT) M1 matrix (100 cases) and latency | BD-129 | 25 small oracles, 25 degenerate/ill-scaled/infeasible, 50 synthetic, plus Haverly, MO-book and a 50-row yield LP: 100/100 correct admissibility per class; p95 < 1 s on the medium monthly LP; objective within 0.05% or $0.01/bbl. QDLDL pin shown if Clarabel is admitted (FE-12). Dense `fsci-opt` linprog may miss the p95 [U]; a miss is a measured miss for BD-249. | gate perf |
+| BD-130 | 0 | G-SUB-OPT fixture matrix and latency readout | BD-129 | Record exactly 100 classified cases from §66.2, including named benchmark cases within the strata or as separate supplemental results. Record correctness and p95 against < 1 s separately. A latency miss closes the readout and activates BD-249. A production G-SUB-OPT pass needs the OPEN-OWN-17 ADR for the chosen backend and all applicable predicates. Scored claims wait for a qualified scope. | gate perf |
@@ -985,1 +985,1 @@
-| BD-249 | 3 | EPIC dual simplex only on a measured miss; G-M3-SIMPLEX; KILL-M3-SOLVER *(conditional: measured-miss)* | BD-130, BD-097 | Opened only if BET-06's falsifier or G-SUB-OPT latency failed. KILL-M3-SOLVER keeps the M1 backend (Clarabel only if OPEN-OWN-17 admitted it). | gate perf |
+| BD-249 | 3 | EPIC dual simplex repair on measured miss *(conditional: measured-miss)* | BD-097, BD-129 | Split when BD-097 records the BET-06 miss or BD-130 records the latency miss. A trigger is the corresponding completed receipt. Compare to the offline HiGHS oracle and check the rank and speed predicates of G-M3-SIMPLEX. Without admitted Clarabel, record its scratch comparison separately and retain the admitted suite backend if the candidate fails. | gate perf |
@@ -986,1 +986,1 @@
-| BD-250 | 2 | G-SUB-OPT re-run at M3 with every admitted backend | BD-130, BD-242 | The 100-case matrix and latency targets hold for each backend in use. | gate |
+| BD-250 | 2 | G-SUB-OPT re-run at M3 with every admitted backend | BD-130, BD-242, BD-249 | Consume the repair or not-triggered disposition. Test the matrix, latency and OPEN-OWN-17 admission for every backend proposed for production. Record a scoped refusal when a backend fails. | gate |
```

## R1-cod_1-10 — Make exit conditions explicit and testable on every branch

**Target** `planning/plan_parts/14_partXI.md` §70.2, “with every gate record attached”  
**Category** architecture  
**Severity** high

A gate record can hold Fail, Pending or NotApplicable under §66.1. BD-104 already has an example of an accepted scope change through KILL-M0-1. Attachment alone accepts false greens, while requiring a Pass everywhere deadlocks the declared kills, owner holds and research no-results. Use one generated exit table with evidence producers, verdicts and separate activation decisions. Include scenario checks so a fresh agent can reproduce the default path.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -36,4 +36,1 @@
-1. **Gates end phases (ADR-018).** A phase is open until its exit bead closes with every gate record attached. Phase
-   ordinals: WK0 = 0, M0 = 1, M1 = 2, M2-PILOT = M2-PUBLIC = 3, M3 = 4, M4 = 5, M5 = 6, M6 = 7. The *current phase* is
-   the lowest ordinal whose exit record is not closed. M2 closes when M2-PUBLIC closes; M2-PILOT closes on its own
-   record if a pilot is signed and never holds M3 back (FE-04).
+ 1. **Gates end phases (ADR-018).** Each phase exit uses a generated table of gate and arm, producer bead, prerequisite scope, permitted verdict and required evidence. Pass needs the §66 record. A scoped exit names the authorized fallback, withheld claims and evidence. Pending remains blocking unless that exit table explicitly permits a scoped disposition. Ordinals are WK0 = 0, M0 = 1, M1 = 2, both M2 branches = 3, M3 = 4, M4 = 5, M5 = 6 and M6 = 7. The current phase is the lowest ordinal with an open exit, using the public exit for M2. The pilot has its own independent exit. See §66.8 for M3 spending.
@@ -63,2 +60,1 @@
-6. **Kills are decisions with fallbacks.** A kill bead closes either way. Its record names the outcome and the
-   fallback beads it opens. A kill never deletes work; it narrows a claim.
+ 6. **Kills are decisions with fallbacks.** A decision records Fired, NotFired or Pending against §67. A dependent delivery may close on Fired only after its named fallback acceptance passes. Preserve the original gate verdict and log which work the decision activates.
@@ -370,2 +366,1 @@
-6. **Conditional beads** open on a named trigger (a failed receipt, a measured miss, a signed pilot, an owner ruling).
-   If the trigger never fires, the bead closes as not-triggered, citing the evidence that it did not.
+ 6. **Conditional beads** declare a trigger producer and a decision deadline or phase event. A resolved negative trigger produces an evidenced not-triggered disposition for that scope. A pending trigger stays held and must not be offered by the ready-set selector. A later positive trigger opens the matching new scope. Generate exit-closure tests for direct and fallback toolchains, owner defaults, a signed pilot and no pilot. Lint every acceptance prerequisite against the graph or a declared external receipt.
```

## R1-cod_1-11 — Close WK0 on evidence for both archive and workspace

**Target** `planning/plan_parts/14_partXI.md` §70.3 and §72.7, “G-DATA-SNAP-00: 10/10”  
**Category** correctness  
**Severity** high

BD-013 reaches only the archive branch. The phase table also ships the owner packet, forecast skeleton, registry drafts and native workspace receipt, leaving the current-phase calculation without a WK0 exit bead covering those outputs. The archive runbook counts a scratch copy even though Part VII requires durable media, one copy off-site and a second-machine rehash.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -98,1 +98,1 @@
-| Exit gate | G-DATA-SNAP-00: 10/10 archived outside git, manifests and URLs committed, two verified copies each |
+| Exit gate | BD-038 closes WK0 on the G-DATA-SNAP-00 record, independent durable-copy verification, the registry drafts, registered forecast evidence, the outreach packet and workspace receipts. |
@@ -484,1 +484,1 @@
-| BD-002 | 0 | Durable archive store named; WK0 archive runbook (OPEN-DEL-02) *(exempt: archive)* | — | `docs/delivery/wk0_archive.md`: fetch; record URL, UTC, HTTP status, bytes, BLAKE3; write two copies on independent devices (one under `$BIG_SCRATCH`); the repository keeps locator rows only. Dry run on one small file: both copies re-hash equal. | archive |
+| BD-002 | 0 | Durable archive store named; WK0 archive runbook (OPEN-DEL-02) *(exempt: archive)* | — | `docs/delivery/wk0_archive.md`: fetch; record URL, UTC, HTTP status, bytes, BLAKE3; write two copies on independent devices (one off-site, with neither counted copy on scratch storage); the repository keeps locator rows only. Dry run on one small file: both copies re-hash equal. | archive |
@@ -511,1 +511,1 @@
-| BD-021 | 0 | Workspace skeleton, toolchain pin and week-1 compile receipt | — | `Cargo.toml` workspace with `asupersync = "=0.7.0"`; `rust-toolchain.toml` = `nightly-2026-08-31` (provisional until G-SUB-RESOLVE); `CARGO_TARGET_DIR` derived from `$BUILD_SSD`. Test: `cargo metadata` shows one asupersync package id; receipt (`rustc -Vv`, host triple, lockfile BLAKE3) for aarch64 and x86-64 in `evidence/<bead>/`. | e2e receipt |
+| BD-021 | 0 | Workspace skeleton, toolchain pin and week-1 compile receipt | — | `Cargo.toml` workspace with `asupersync = "=0.7.0"`; `rust-toolchain.toml` = `nightly-2026-08-31` (provisional until G-SUB-RESOLVE); `CARGO_TARGET_DIR` derived from `$BUILD_SSD`. Test: `cargo metadata` shows one asupersync package id; receipt (`rustc -Vv`, host triple, lockfile BLAKE3) for aarch64 and x86-64 in `evidence/<bead>/`. Work may start immediately. An owner-packet delivery receipt from BD-001 is required before Commit 1. | e2e receipt |
@@ -528,1 +528,1 @@
-| BD-038 | 1 | `xtask archive verify`: re-hash both archive copies from locators | BD-035, BD-013 | Reads `registries/archive_snapshots.toml`, re-hashes both copies and reports 10/10 corpora with byte counts. Liveness: a flipped byte in copy B is found and named; `SOURCE_GONE` rows are kept, never replaced by a substitute file. | archive gate |
+| BD-038 | 0 | WK0 exit and independent archive-copy verification | BD-035, BD-013, BD-015, BD-016, BD-019, BD-020, BD-024, BD-026, BD-037 | From a second machine re-hash both durable stores, including the off-site copy, against the committed locator manifest. A bad copy fails. Attach each delivery receipt and the WK0 watch-list readout before closing. Keep G-DATA-SNAP-00 red for a missing corpus and record any resulting scope decision separately. | archive gate human |
```

## R1-cod_1-12 — Schedule FA title evidence and qualify the shadow fallback independently

**Target** `planning/plan_parts/14_partXI.md` §72.7, “G-ACC-01: shadow ledger vs FA”  
**Category** correctness  
**Severity** high

BD-246 can run before BD-244 provides its title and RIN inputs. Its FA comparison remains hard-required after BD-245 takes KILL-FA-01. §66.6 and §67.3 distinguish FA certification from the local C0 ledger, so prove the applicable path rather than treating a blocker list as certification.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -973,1 +973,1 @@
-| BD-245 | 2 | EPIC `production` bridge; G-M3-FA; KILL-FA-01 | BD-221, BD-243 | A sampled company-year certifies to the cent, or a blocker list; KILL-FA-01 → local C0 ledger labelled "no FA certification". | gate |
+| BD-245 | 2 | EPIC production FA bridge, G-M3-FA and KILL-FA-01 disposition | BD-221, BD-243, BD-244 | Apply §66.6 using `fad` and `fa-verify` on a sampled company-year to the cent, random and boundary strata, and replay of every eligible accounting promotion. If §67.2 fires, keep G-M3-FA failed or unavailable and produce the local C0 fallback evidence and blocker list. | gate |
@@ -974,1 +974,1 @@
-| BD-246 | 2 | G-ACC-01: shadow ledger vs FA | BD-245 | Sampled episodes agree to the cent; INV-ACC-01..03 hold. | gate |
+| BD-246 | 2 | G-ACC-01 and the declared local-ledger disposition | BD-245, BD-244 | Compare sampled episodes to FA to the cent when admitted. On KILL-FA-01, replay against independent seeded C0 known answers and label output “no FA certification”. Exercise two owners in one tank, RIN eligibility/lifecycle and INV-ACC-01..03 on both paths. Exclude unaudited financial scores from qualified outputs. | gate |
```

## R1-cod_1-13 — Use the registered statistical units for G-GYM-04 and G-GYM-05

**Target** `planning/plan_parts/14_partXI.md` §70.7 and §72.7, “500 adaptive submissions” and “CI contains 0”  
**Category** correctness  
**Severity** high

A CI may exclude zero and still establish equivalence, or contain zero and fail equivalence on an adverse stratum. Adaptive submissions within one campaign cannot estimate the campaign-level error rate as independent trials. §66.5 and G-VV-RGX-03 already specify the appropriate audit units.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -156,1 +156,1 @@
-| Exit gates | G-M2PUB-HINDCAST (≥ 14/18 in band); G-M2PUB-SPEC (product-property oracles via user-table hooks); G-M2PUB-LEADER (foil and `dt/2`, `tol/10`, EOS exploitation audits clean); G-M2PUB-USE (≥ 2 external adopters); G-GYM-04 (mark-bias CI contains 0 with width ≤ MDE); G-GYM-05 (500 adaptive no-signal submissions, false promotion ≤ α, power ≥ 0.8 on a planted +MDE agent) |
+| Exit gates | G-M2PUB-HINDCAST (≥ 14/18 in band); G-M2PUB-SPEC (product-property oracles via user-table hooks); G-M2PUB-LEADER (foil and `dt/2`, `tol/10`, EOS exploitation audits clean); G-M2PUB-USE (≥ 2 external adopters); G-GYM-04 (equivalence per §66.5); G-GYM-05 (false promotion and power per independently replicated campaign, §66.5) |
@@ -904,1 +904,1 @@
-| BD-215 | 1 | G-GYM-05 lanes | BD-214 | 500 adaptive submissions on a no-signal battery give false-promotion ≤ α; power ≥ 0.8 on a planted +MDE agent. | gate study |
+| BD-215 | 1 | G-GYM-05 campaign audit | BD-214 | Predeclare independent no-signal and planted +MDE campaign counts, the adaptive submissions per campaign and precision. Count campaigns with any false promotion and campaigns detecting the planted effect. Report both denominators and intervals, with false-promotion ≤ α and power ≥ .80 per §66.5. Plant seed reuse and verify refusal on a separate liveness case. | gate study |
@@ -905,1 +905,1 @@
-| BD-216 | 1 | G-GYM-04 mark audit | BD-214, BD-163 | Per agent, the mark-bias 95% CI contains 0 with width ≤ MDE (run-out audits). | gate study |
+| BD-216 | 1 | G-GYM-04 mark equivalence audit | BD-214, BD-163 | Predeclare margin m and adverse-state strata. Use paired mark errors with independent run-outs. Pass only when each required equivalence interval lies inside [−m, +m] under §66.5. Record the independent denominators and a planted mark error that fails. | gate study |
@@ -1036,1 +1036,1 @@
-| BD-264 | 3 | EPIC `forl-capital`; scored CapitalAllocator seat at M4 (FE-26); G-CAP-01; G-M4-CAP | BD-243, BD-133, BD-260 | E065 decomposition closes on 20 seeded candidates; ≥ 5 historical capex/M&A hindcasts with temporal-cone certificates; M&A verbs carry the C106 guard. | gate |
+| BD-264 | 3 | EPIC `forl-capital`; scored CapitalAllocator seat at M4 (FE-26); G-CAP-01; G-M4-CAP | BD-243, BD-133, BD-260, BD-262 | E065 decomposition closes on 20 seeded candidates; ≥ 5 historical capex/M&A hindcasts with temporal-cone certificates; M&A verbs carry the C106 guard. Promotion of marked Capital scoring requires a BD-262 four-check pass on the applicable battery. On failure apply the registered raw-season path and keep the marked claim withheld. | gate |
```

## R1-cod_1-14 — Bind pilot intake and G-WAR-05 to their real evidence producers

**Target** `planning/plan_parts/14_partXI.md` §70.6 and §72.7, “G-DATA-01..03: NDA, no-egress cyber review”  
**Category** correctness  
**Severity** high

A contract cannot prove successful snapshot import. §66.9 requires a G-SEC-02 external receipt before production data is ingested, distinct from the §66.5 no-egress cyber review. BD-235 also claims BET-14a status without depending on BD-234. Give the pilot exit a documented optional grant status without waiting months for an inactive promotion lane. G-SEC-02 applies to production data intake, leaving synthetic deployment rehearsals available.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -145,1 +145,1 @@
-| Exit gates | G-DATA-01..03 (NDA, no-egress cyber review, 6–12-month snapshot); G-M2P-PARITY (every delta explained); G-M2P-FINDING (≥ $2M/yr or ≥ 0.5%, attested `Reviewed{against}`, or an honest null); G-M2P-PROG (reuse cited in minutes); G-WAR-04 (≥ 29 salts, zero misses: 0.9^29 ≈ 0.047, so the catch rate exceeds 90% at 95% confidence; derived); G-WAR-05 conditional, with the six FE-15 steps (n_req 59 for SEV1 and 299 for SEV2, matching ⌈ln 0.05 / ln(1 − p)⌉ at p = 5% and 1%; derived check) |
+| Exit gates | G-DATA-01..03 (NDA, no-egress cyber review, 6–12-month snapshot); G-SEC-02 before production data intake; G-M2P-PARITY (every delta explained); G-M2P-FINDING (≥ $2M/yr or ≥ 0.5%, attested `Reviewed{against}`, or an honest null); G-M2P-PROG (reuse cited in minutes); G-WAR-04 (≥ 29 salts, zero misses: 0.9^29 ≈ 0.047, so the catch rate exceeds 90% at 95% confidence; derived); G-WAR-05 conditional, with the six FE-15 steps (n_req 59 for SEV1 and 299 for SEV2, matching ⌈ln 0.05 / ln(1 − p)⌉ at p = 5% and 1%; derived check) |
@@ -933,1 +933,1 @@
-| BD-228 | 1 | G-DATA-01..03: NDA, no-egress cyber review, 6–12-month snapshot agreement *(exempt: outreach; conditional: pilot-signed)* | BD-016 | Signed agreement referenced by digest (contents stay with the tenant); the cyber review's conditions become deployment tests in BD-229. | human gate |
+| BD-228 | 1 | G-DATA-01 signed NDA, named sponsor and data steward *(exempt: outreach; conditional: pilot-signed)* | BD-016 | Verify a signed, tenant-held agreement and roles by digest. Hand its no-egress conditions to BD-229. | human gate |
@@ -934,1 +934,1 @@
-| BD-229 | 1 | Air-gapped on-prem deployment on read-only exports *(conditional: pilot-signed)* | BD-228, BD-176, BD-207 | No-egress test: every socket attempt refused and logged; binary digest matches the release; no OT client in the closure (INV-WAR-5). | e2e authority |
+| BD-229 | 1 | G-DATA-02 and G-SEC-02 deployment admission *(conditional: pilot-signed)* | BD-228, BD-176, BD-207 | Verify the signed no-egress cyber review, read-only fixture deployment, approved binary digest and zero OT client dependencies. Attach the independent G-SEC-02 report for that build and deployment scope before authorizing production data intake. | e2e authority gate |
@@ -935,1 +935,1 @@
-| BD-230 | 1 | Snapshot import with tenant walls (`PilotObserved`) *(conditional: pilot-signed)* | BD-229, BD-048 | Planning-model case, historian/LIMS extracts and the reconciliation pack import with tenant and wall sets; nothing leaves the tenancy. | ingest |
+| BD-230 | 1 | G-DATA-03 snapshot acceptance *(conditional: pilot-signed)* | BD-229, BD-048 | An authorized 6–12-month read-only snapshot imports with tenant walls, coverage and explained rejections. Missing or stale deployment clearance prevents ingestion. | ingest gate |
@@ -940,1 +940,1 @@
-| BD-235 | 1 | M2-PILOT exit review *(conditional: pilot-signed)* | BD-231, BD-232, BD-233 | Records for every M2-PILOT gate or kill; BET-14a status; the post-M2 write lane is not opened here. | gate human |
+| BD-235 | 1 | M2-PILOT exit review *(conditional: pilot-signed)* | BD-231, BD-232, BD-233 | Record base pilot gate outcomes and link BD-234 evidence if available. An unqualified grant has an explicit Pending or NotApplicable status, with the pilot staying A2 + P per §66.5. Pilot exit does not activate the write lane. | gate human |
```

## R1-cod_1-15 — Prove default null-dispatch authority without a pilot or production keys

**Target** `planning/plan_parts/14_partXI.md` §72.7, “G-M5-AUTH”  
**Category** correctness  
**Severity** high

BD-273 depends on an owner-triggered adapter bead whose absence is the default. BD-272 alone has a hard pilot edge. Distinguish the unconditional null-path evidence from optional, separately authorized dispatch and gate the additional matrix on the actual routed configuration. §66.9 cites G-WAR-07 as undefined for adapters, while §47.6 defines a conduct diagnostic with that ID. Use G-MKT-07 and the §47.6 liveness test for the market only, and keep adapter activation closed pending resolution of the registry conflict.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -1063,1 +1063,1 @@
-| BD-269 | 3 | EPIC W2 company board: `multi-site`; capital `scored` in batteries (FE-26); BET-20; KILL-GYM-SEAT | BD-264, BD-247, BD-263, BD-267, BD-268 | BET-20: the W2 agent cast beats the integrated BL-LP company cast at the declared MDE with zero requirement violations within two battery versions; otherwise seats stay advisory. | gate study |
+| BD-269 | 3 | EPIC W2 company board: `multi-site`; capital `scored` in batteries (FE-26); BET-20; KILL-GYM-SEAT | BD-264, BD-247, BD-263, BD-267, BD-268 | BET-20: the W2 agent cast beats the integrated BL-LP company cast at the declared MDE with zero requirement violations within two battery versions; otherwise seats stay advisory under BET-20. Evaluate KILL-GYM-SEAT separately on the §67.2 equal-value co-player swap, with a failing rank-band change scored at company level only. | gate study |
@@ -1064,1 +1064,1 @@
-| BD-270 | 3 | EPIC MX3L behind KILL-GYM-W3: conduct diagnostics, tenant taint walls, `deployable = false` (P-22); G-M5-MARKET | BD-251, BD-048, BD-268 | Trading verbs carry CME Tag 50 and firm-wide aggregation (C098); closure-spike hindcasts reproduce with 0 arbitrage leaks; G-MKT-05 no-free-lunch probes clean. | gate |
+| BD-270 | 3 | EPIC MX3L behind KILL-GYM-W3: conduct diagnostics, tenant taint walls, `deployable = false` (P-22); G-M5-MARKET | BD-251, BD-048, BD-268 | Trading verbs carry CME Tag 50 and firm-wide aggregation (C098); closure-spike hindcasts reproduce with 0 arbitrage leaks; G-MKT-05 no-free-lunch probes and G-MKT-07 conduct diagnostics pass. Apply the §47.6 planted and honest controls to each MX3L battery version. | gate |
@@ -1073,1 +1073,1 @@
-| BD-271 | 3 | EPIC file adapters as `forl-warrantd` features, only by owner ruling (OPEN-OWN-01, OPEN-OWN-13) *(conditional: owner-ruling)* | BD-223, BD-001, BD-268 | Without the rulings the adapters build but are not wired; with them, every effect carries its token and digest. | authority |
+| BD-271 | 3 | EPIC file adapters as `forl-warrantd` features, only by owner ruling (OPEN-OWN-01, OPEN-OWN-13) *(conditional: owner-ruling)* | BD-223, BD-001, BD-222, BD-268 | Keep the package capability dormant. Activation additionally requires OPEN-OWN-19 and BD-222's production ceremony receipt, an explicit dispatch admission row correcting the G-WAR-07 registry conflict, and the routed authority matrix. Test allowed effects on approved fixtures and refusal on wrong token or digest. | authority |
@@ -1074,1 +1074,1 @@
-| BD-272 | 3 | BET-14b on the post-M2 pilot write lane: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record (FE-13) *(conditional: pilot-write-lane)* | BD-271, BD-234 | Conditional on OPEN-OWN-01 option (c) and OT/cyber review (DR-X5-14); no A3/A4 outside FORL's ledger before M5. | authority study |
+| BD-272 | 3 | BET-14b on the post-M2 pilot write lane: DC-LAB via the LIMS conduit, DC-SCHED as schedule-of-record (FE-13) *(conditional: pilot-write-lane)* | BD-271, BD-234 | Record the affirmative signed pilot write-lane clearance and OPEN-OWN-01 option (c) before activating this branch. Absent clearance is recorded as a scoped inactive lane. Test DC-LAB and DC-SCHED separately against the admitted authority and applicability evidence. | authority study |
@@ -1075,1 +1075,1 @@
-| BD-273 | 3 | G-M5-AUTH | BD-271, BD-270 | 0 unauthorized effects and 0 wall breaches across 1,000 LabRuntime DPOR seeds. | gate authority |
+| BD-273 | 3 | G-M5-AUTH on null dispatch and on each routed configuration | BD-223, BD-270 | Run the default null-dispatch matrix with 0 unauthorized effects or wall breaches over 1,000 LabRuntime DPOR seeds. Run a separate matrix against an optional BD-271 build before enabling that build's routes. Record positive controls and the planted violations. | gate authority |
@@ -1083,1 +1083,1 @@
-| BD-274 | 1 | M5 exit review with the KILL-M5-SCALE decision | BD-268, BD-269, BD-270, BD-273 | G-M5-ADOPT (≥ 3 pilot sites or ≥ 5 institutional or research teams); < 2 multi-site deployments fires KILL-M5-SCALE (single site plus regional benchmark). | gate human wip |
+| BD-274 | 1 | M5 exit review with the KILL-M5-SCALE decision | BD-268, BD-269, BD-270, BD-273 | G-M5-ADOPT (≥ 3 pilot sites or ≥ 5 institutional or research teams, with appropriate scope and a recorded G-M5-ADOPT verdict); < 2 multi-site deployments fires KILL-M5-SCALE (single site plus regional benchmark). | gate human wip |
```

## R1-cod_1-16 — Create an M6 exit and include the final admitted configurations

**Target** `planning/plan_parts/14_partXI.md` §70.11 and §72.7, “G-M6-EXT”  
**Category** correctness  
**Severity** high

There is no M6 exit bead. BD-279 is external certification only and can close independently of BD-275–BD-278. BD-278 currently can prove replay on pre-M6 slices, and BD-276 lacks §66.6's decision-optimum admission. Preserve the existing phase boundaries and aggregate the three evidence arms and DAE disposition in their own exit row.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -345,1 +345,2 @@
-| WP-M6-01 | Calibrate-down and the twin of record (epic beads) | Flange, Pipestill, Crosscheck | M6 | forl-fsim-worker `l3-physics`; forl-unitops L2/L3 rungs | M5-03 | G-M6-CALDOWN, G-M6-REPLAY, G-M6-EXT, KILL-M6-L3 | BD-275–BD-279 (5) |
+| WP-M6-01 | Calibrate-down and the twin of record (epic beads) | Flange, Pipestill, Crosscheck | M6 | forl-fsim-worker `l3-physics`; forl-unitops L2/L3 rungs | M5-03 | G-M6-CALDOWN, G-M6-REPLAY, G-M6-EXT, KILL-M6-L3 | BD-275–BD-279 (5) |
+|| WP-M6-02 | M6 exit | Crosscheck | M6 | — | M6-01 | M6 exit record | BD-280 (1) |
@@ -1093,1 +1094,1 @@
-| BD-276 | 4 | EPIC calibrate-down with decision-oriented surrogate gating (C127); G-M6-CALDOWN; KILL-M6-L3 | BD-275 | L3 → L1 error < 1.5% at the B1 speed target; too slow or fragile → calibrated L1/L2 stay authoritative. | gate |
+| BD-276 | 4 | EPIC calibrate-down with decision-oriented surrogate gating (C127); G-M6-CALDOWN; KILL-M6-L3 | BD-275 | L3 → L1 error < 1.5% at the B1 speed target and recovery of known optima on the seeded planning benchmarks (§66.6). A failed model stays outside scored paths. KILL-M6-L3 requires a passing calibrated L1/L2 fallback receipt. | gate |
@@ -1095,1 +1096,1 @@
-| BD-278 | 4 | G-M6-REPLAY | BD-207, BD-210, BD-274 | C0 money and mass, and C1 trajectories, replay across versions. | gate |
+| BD-278 | 4 | G-M6-REPLAY | BD-207, BD-210, BD-274, BD-276, BD-277 | Record the qualified configuration, including the accepted L3 or L1/L2 scope and DAE disposition. Replay C0 money and mass and C1 trajectories across the named versions per §66.6. | gate |
@@ -1096,1 +1097,7 @@
-| BD-279 | 4 | G-M6-EXT | BD-207, BD-240, BD-274 | ≥ 1 external agent certified offline by `forl-verify`. | gate |
+| BD-279 | 4 | G-M6-EXT | BD-207, BD-240, BD-278 | Certify ≥ 1 external agent offline against the admitted M6 configuration, per §66.6. Record the verifier and bundle evidence and a rejected control. | gate |
+
+#### WP-M6-02 · M6 exit (M6; Crosscheck)
+
+| Bead | P | Title | Depends on | Acceptance (test) | Log |
+|---|---|---|---|---|---|
+| BD-280 | 1 | M6 exit review | BD-276, BD-277, BD-278, BD-279 | Attach disposition and evidence for G-M6-CALDOWN, G-M6-REPLAY, G-M6-EXT and the admitted DAE lane. Record qualified configurations and watch-list, WIP and owner-packet readouts. Apply the authorized KILL-M6-L3 fallback when needed. | gate human wip |
```

## R1-cod_1-17 — Give BET-19 an early oracle lane and RECONV a terminal decision

**Target** `planning/plan_parts/14_partXI.md` §70.11 and §72.7, “l3-physics worker after RECONV”  
**Category** correctness  
**Severity** high

BD-266 expects a ranking change by M4, BD-155 can close with oracle unavailable, and the only scheduled L3 worker is BD-275 in M6 after BD-266. RECONV appears in Part VIII and FD-14 but has no resolved predicate in §66 or producer in Part XI. An M4 decision needs an offline named source or an honest unavailable verdict and a separate M5 deadline. Neither implies M6 worker admission.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -1038,1 +1038,1 @@
-| BD-266 | 3 | BET-19: an L3 or MTHS lane passes per-unit admission | BD-155, BD-099, BD-259 | Changes a crude-pair or mode ranking that the L1/L2 world gets wrong at > $0.25/bbl, on a frozen pair, by M4; none by M5 → L3 stays calibration-only. | study |
+| BD-266 | 3 | BET-19 offline L3 or MTHS test and M4 readout | BD-155, BD-099, BD-259 | Before M4 review, pin one existing offline oracle or isolated MTHS prototype and run the ADR-019 admission test on a frozen pair. Record the ranking and error in $/bbl against the > $0.25/bbl predicate. An unavailable oracle yields Pending, with a named M5 readout. If no lane qualifies by the M5 readout, L3 stays calibration-only. | study |
@@ -1054,1 +1054,1 @@
-| BD-268 | 1 | M4 exit review | BD-259, BD-262, BD-263, BD-264, BD-265, BD-267, BD-261 | Records for every M4 row of §70.9; M5 epics split into beads. | gate human wip |
+| BD-268 | 1 | M4 exit review | BD-259, BD-262, BD-263, BD-264, BD-265, BD-267, BD-261, BD-266 | Records for every M4 row of §70.9; M5 epics split into beads. | gate human wip |
@@ -1083,1 +1083,1 @@
-| BD-274 | 1 | M5 exit review with the KILL-M5-SCALE decision | BD-268, BD-269, BD-270, BD-273 | G-M5-ADOPT (≥ 3 pilot sites or ≥ 5 institutional or research teams); < 2 multi-site deployments fires KILL-M5-SCALE (single site plus regional benchmark). | gate human wip |
+| BD-274 | 1 | M5 exit review with the KILL-M5-SCALE decision | BD-268, BD-269, BD-270, BD-273, BD-266 | Record BET-19's M5 readout and carry its disposition into M6. G-M5-ADOPT (≥ 3 pilot sites or ≥ 5 institutional or research teams); < 2 multi-site deployments fires KILL-M5-SCALE (single site plus regional benchmark). | gate human wip |
@@ -1092,1 +1092,1 @@
-| BD-275 | 4 | EPIC `l3-physics` worker after RECONV; L2/L3 rungs | BD-099, BD-266, BD-274 | Inside-out columns, 5–10-lump FCC and the other B5 M6 models behind per-unit admission (ADR-019). | e2e |
+| BD-275 | 4 | EPIC per-unit L2/L3 admission and optional L3 worker | BD-099, BD-266, BD-274 | Bind the FD-14 worker receipt to a pinned FS revision and the lead's explicit RECONV admission predicate [U]. Until both are available, keep qualifying offline oracles in calibration and run the L1/L2 fallback. Exercise each admitted unit against its ADR-019 oracle and closure cases. | e2e gate |
```

## R1-cod_1-18 — Use §60.9's refusal meanings and exits in runnable acceptance tests

**Target** `planning/plan_parts/14_partXI.md` §70.16 and §72.7, “an undeclared budget refuses 915”  
**Category** correctness  
**Severity** high

IDs 915, 513, 921–926, 931–934 and 941–944 exist but Part XI tests them for different causes. A literal implementation could pass the bead by returning a wrong family or exit. §60.9 binds each family. Refusal 205 in BD-176 is already correct despite the contradictory drafter note. The dual-bound condition uses 211 only when the consumer requires the bound.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -109,1 +109,1 @@
-| Exit gates | G-SUB-RESOLVE and INT-AS-001 (one asupersync id); G-M0-CROSSWALK (≥ 98% of 124 US CDU sites, i.e. ≥ 122; 100% Canadian; 0 float-ID corruption; against an independent census); G-M0-INTEGRITY (505, 506, 508, 513, leaf perturbation, one id); G-M0-FIDELITY (≥ 90% blind plus reader parity); G-WAR-01/02; C0 cross-ISA replay; G-M0-FORECAST (≥ 10 timestamped uncalibrated registrations) |
+| Exit gates | G-SUB-RESOLVE and INT-AS-001 (one asupersync id); G-M0-CROSSWALK (≥ 98% of 124 US CDU sites, i.e. ≥ 122; 100% Canadian; 0 float-ID corruption; against an independent census); G-M0-INTEGRITY (505, 506, 508, leaf perturbation, one id); G-M0-FIDELITY (≥ 90% blind plus reader parity); G-WAR-01/02; C0 cross-ISA replay; G-M0-FORECAST (≥ 10 timestamped uncalibrated registrations) |
@@ -273,1 +273,1 @@
-scored M1 planning claim and M3 re-runs it), OPEN-CLK-01 (same-tick classes; default: undeclared ties refuse 934),
+scored M1 planning claim and M3 re-runs it), OPEN-CLK-01 (same-tick classes; default: undeclared ties refuse 944),
@@ -375,1 +375,1 @@
-   915. Bulk bytes go under `$BIG_SCRATCH` or `$BUILD_SSD`; no bead hardcodes a volume path.
+   919. Bulk bytes go under `$BIG_SCRATCH` or `$BUILD_SSD`; no bead hardcodes a volume path.
@@ -516,1 +516,1 @@
-| BD-026 | 0 | CI lanes on native aarch64 and x86-64 with declared job budgets | BD-021 | RG0 and RGR run on every PR; the nightly lane is capped at 32 core-hours (OPEN-OWN-16 default). Every job declares cores, memory and wall time. Test: both lanes green on the skeleton; a budget-less job fixture exits 2 with 915. | perf gate |
+| BD-026 | 0 | CI lanes on native aarch64 and x86-64 with declared job budgets | BD-021 | RG0 and RGR run on every PR; the nightly lane is capped at 32 core-hours (OPEN-OWN-16 default). Every job declares cores, memory and wall time. Test: both lanes green on the skeleton; a budget-less job fixture exits 2 with 919. | perf gate |
@@ -523,1 +523,1 @@
-| BD-033 | 0 | `forl-runtime`: the one `Cx`, regions, `JobBudget`, cancellation, seed tree, lab harness | BD-031 | Budgets enforced with retries charged cumulatively: exhaustion refuses 903 (exit 4); an undeclared budget refuses 915 (exit 2). Cancellation drains a region with no orphan task under LabRuntime; the seed tree reproduces from its root on both ISAs. | e2e refusal perf |
+| BD-033 | 0 | `forl-runtime`: the one `Cx`, regions, `JobBudget`, cancellation, seed tree, lab harness | BD-031 | Budgets enforced with retries charged cumulatively: exhaustion refuses 903 (exit 4); an undeclared budget refuses 919 (exit 2). Cancellation drains a region with no orphan task under LabRuntime; the seed tree reproduces from its root on both ISAs. | e2e refusal perf |
@@ -564,1 +564,1 @@
-| BD-051 | 1 | Imported claims: incumbent outputs, vendor figures, announcements (§12, MOR D001) | BD-047 | Imported values enter as `Reported` with source and are never `gate_eligible`; adjudication creates a separate claim. Test: an unadjudicated imported text used as an authority input refuses with the `unadjudicated_imported_text` row of 301–313. | e2e refusal |
+| BD-051 | 1 | Imported claims: incumbent outputs, vendor figures, announcements (§12, MOR D001) | BD-047 | Imported values enter as `Reported` with source and are never `gate_eligible`. Adjudication creates a separate claim. An unreviewed `Assertion` supplied as a decisive evidence input refuses 208 (§60.9). Test: an unadjudicated imported text used as an authority input refuses with the `unadjudicated_imported_text` row of 301–313. | e2e refusal |
@@ -581,1 +581,1 @@
-| BD-060 | 0 | `forl-clock`: integer DES, decision-clock registry, canonical same-tick order | BD-030, BD-033 | Order key `(SimTimeNs, PriorityClass, StableId)`; same-tick precedence fixtures (FE-05) pass; an undeclared tie refuses 934; a non-integral fixed period refuses 109. | e2e refusal |
+| BD-060 | 0 | `forl-clock`: integer DES, decision-clock registry, canonical same-tick order | BD-030, BD-033 | Order key `(SimTimeNs, PriorityClass, StableId)`; same-tick precedence fixtures (FE-05) pass; an undeclared tie refuses 944; a non-integral fixed period refuses 109. | e2e refusal |
@@ -665,1 +665,1 @@
-| BD-098 | 0 | `forl-matdb` catalogue manifest, no assay in the M0 slice (FE-02) | BD-034, BD-039 | Wrong catalogue → 513 (exit 6); right catalogue with wrong bytes → 505; missing → 506; any pack emission refuses 914 until OPEN-OWN-02. | e2e refusal |
+| BD-098 | 0 | `forl-matdb` catalogue manifest, no assay in the M0 slice (FE-02) | BD-034, BD-039 | Wrong catalogue → 915 (exit 6); right catalogue with wrong bytes → 505; missing → 506; any pack emission refuses 914 until OPEN-OWN-02. | e2e refusal |
@@ -670,1 +670,1 @@
-| BD-103 | 0 | G-M0-INTEGRITY (alias GATE-M0-INTEGRITY) | BD-074, BD-062, BD-039, BD-098, BD-092 | Tamper → 505, missing → 506, Tier-C misuse → 508, wrong catalogue → 513; 100% leaf-perturbation pass; one asupersync id in `Cargo.lock`. Each arm two-directional. | gate refusal |
+| BD-103 | 0 | G-M0-INTEGRITY (alias GATE-M0-INTEGRITY) | BD-074, BD-062, BD-039, BD-098, BD-092 | Tamper → 505, missing → 506, Tier-C misuse → 508, record the separate wrong-catalogue check from BD-098 as 915 and publication-guard failure as 513 (exit 7 when exercised); 100% leaf-perturbation pass; one asupersync id in `Cargo.lock`. Each arm two-directional. | gate refusal |
@@ -690,1 +690,1 @@
-| BD-109 | 0 | `forl-thermo-bridge`: sole importer of `fs_thermochem`, capped at one-host (§55) | BD-054, BD-052, BD-039 | Outside the validity box → 106; unbracketed flash → 941; ambiguous → 942; reference-state mismatch → 945. Heavy, H₂ and aqueous regimes are labelled uncertified (P-15). | e2e refusal |
+| BD-109 | 0 | `forl-thermo-bridge`: sole importer of `fs_thermochem`, capped at one-host (§55) | BD-054, BD-052, BD-039 | Outside the validity box → 106; unbracketed flash → 923, ambiguous flash → 922 and reference-state mismatch → 924, with §60.9 exits. Heavy, H₂ and aqueous regimes are labelled uncertified (P-15). | e2e refusal |
@@ -731,1 +731,1 @@
-| BD-127 | 0 | `forl-plan`: formulations, three-gap `PlanCertificate`, `Solve` | BD-052, BD-043, BD-046 | A certificate states primal, dual and model gaps; a plan read after its inputs changed refuses 926. | e2e refusal |
+| BD-127 | 0 | `forl-plan`: formulations, three-gap `PlanCertificate`, `Solve` | BD-052, BD-043, BD-046 | A certificate states primal, dual and model gaps; a plan read after its inputs changed refuses 934. | e2e refusal |
@@ -732,1 +732,1 @@
-| BD-128 | 0 | `forl-opt` backends: `fsci-opt` and `fmine-lp`; `clarabel` feature blocked by OPEN-OWN-17 | BD-127, BD-033, BD-097 | With the feature off the crate builds and passes; enabling `clarabel` fails `check-deps` until the ruling ADR exists (FE-17). 921 not converged; 922 too large. | e2e refusal |
+| BD-128 | 0 | `forl-opt` backends: `fsci-opt` and `fmine-lp`; `clarabel` feature blocked by OPEN-OWN-17 | BD-127, BD-033, BD-097 | With the feature off the crate builds and passes; enabling `clarabel` fails `check-deps` until the ruling ADR exists (FE-17). 931 not converged and 932 too large. | e2e refusal |
@@ -733,1 +733,1 @@
-| BD-129 | 0 | Independent exact checker: rational primal check, outward-rounded dual bounds via `fs-ivl` | BD-128 | Invalid primal → 923; unproved dual → 924; the checker shares no code path with the solver (lint). | e2e refusal |
+| BD-129 | 0 | Independent exact checker: rational primal check, outward-rounded dual bounds via `fs-ivl` | BD-128 | Invalid primal → 933. An unproved dual stays a certificate state until required, then refuses with 211 subcase `dual_unproved`. the checker shares no code path with the solver (lint). | e2e refusal |
@@ -1094,1 +1094,1 @@
-| BD-277 | 4 | EPIC index-1 DAE lane | BD-120, BD-274 | Refusals 931–933 on unsupported index, inconsistent initial conditions and singular algebra. | e2e refusal |
+| BD-277 | 4 | EPIC index-1 DAE lane | BD-120, BD-274 | Refusals 941–943 on unsupported index, inconsistent initial conditions and singular algebra. | e2e refusal |
```

## R1-cod_1-19 — Put the gate registry in charge of IDs and schedule missing records

**Target** `planning/plan_parts/14_partXI.md` §71.2, “Gates named in a WP are defined in §66”  
**Category** correctness  
**Severity** high

The leaf receipt has no §66 row, while §66.1 explicitly delegates G-VV tier IDs to §64.5. HCW1 is a hindcast wave whose exit gate is G-M1-HINDCAST-W1. StudyDecl endpoint and first contrast are evidence for existing rows. Several registered dependencies are only implicit: e.g. G-MKT-05 and G-VV-RG2-06 in M2, and the M2 arm of G-SUB-THERMO has no producer. G-WAR-01 requires its INV-WAR-03 test in M0 even with an M1 rerun.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -293,1 +293,1 @@
-4. Gates named in a WP are defined in §66, kills in §67. This Part only schedules them.
+ 4. Gates resolve to §66 plus its explicit §64.5 tier delegation. Kills resolve to §67, bets to §68, ruling IDs to §69, and refusals to §60.9. Use canonical IDs in WP, acceptance and exit tables. Name local evidence by producer bead or receipt path. Reject phase arms without a producer or a registered scoped disposition.
@@ -324,1 +324,1 @@
-| WP-M1-11 | Fenceline products: archetypes, CVC, hindcasts | Fenceline, Shadow Refinery | M1 | forl-archetype; forl-public `archetype`, `recon` | M1-09 | G-M1-REVEALED-SLATE, HCW1, G-M1-ANCHOR-LIFT | BD-188–BD-195 (8) |
+| WP-M1-11 | Fenceline products: archetypes, CVC, hindcasts | Fenceline, Shadow Refinery | M1 | forl-archetype; forl-public `archetype`, `recon` | M1-09 | G-M1-REVEALED-SLATE, G-M1-HINDCAST-W1, G-M1-ANCHOR-LIFT | BD-188–BD-195 (8) |
@@ -628,1 +628,1 @@
-| BD-084 | 0 | G-WAR-01 (alias GATE-WAR-01) | BD-080, BD-081, BD-082 | INV-WAR-1, -5 and -7 green over the M0 workspace; registries load; ceilings set by ADR. The INV-WAR-3 arm re-runs at M1 (BD-158). | authority gate |
+| BD-084 | 0 | G-WAR-01 (alias GATE-WAR-01) | BD-080, BD-081, BD-082 | INV-WAR-01, -03, -05 and -07 green over the M0 workspace; registries load; ceilings set by ADR. The INV-WAR-3 arm re-runs at M1 (BD-158). | authority gate |
@@ -841,1 +841,1 @@
-Owner crates: forl-archetype; forl-public `archetype`, `recon`. Gates: G-M1-REVEALED-SLATE, HCW1, G-M1-ANCHOR-LIFT.
+Owner crates: forl-archetype; forl-public `archetype`, `recon`. Gates: G-M1-REVEALED-SLATE, G-M1-HINDCAST-W1, G-M1-ANCHOR-LIFT.
@@ -851,1 +851,1 @@
-| BD-193 | 0 | Wave-1 hindcasts (5) and the KILL-M1-ARCH decision | BD-188, BD-149, BD-144 | ≥ 4/5 within trough ±5 pp and half-life ±40%, 0 lookahead, input/target split and a negative control (FE-04); ≥ 2/5 misses fires KILL-M1-ARCH (demote to `SyntheticOnly`; refit L1 cards). | study gate |
+| BD-193 | 0 | G-M1-HINDCAST-W1 (five HCW1 hindcasts) and the KILL-M1-ARCH decision | BD-188, BD-149, BD-144 | ≥ 4/5 within trough ±5 pp and half-life ±40%, 0 lookahead, input/target split and a negative control (FE-04); ≥ 2/5 misses fires KILL-M1-ARCH (demote to `SyntheticOnly`; refit L1 cards). | study gate |
@@ -898,1 +898,1 @@
-Owner crates: forl-arena `confirmation`, forl-geo-sa; forl-public `geo-sa`. Gates: G-GYM-04, G-GYM-05, G-FA prequal
+Owner crates: forl-arena `confirmation`, forl-geo-sa; forl-public `geo-sa`. Gates: G-GYM-04, G-GYM-05, G-SUB-FA prequal
@@ -906,1 +906,1 @@
-| BD-217 | 2 | Credit, hedge and S&O formula and exposure fixtures only (FE-10) | BD-138, BD-133 | Exposure arithmetic exact on fixtures; no accounting or title claim before M3. | e2e |
+| BD-217 | 2 | Credit, hedge and S&O formula and exposure fixtures only (FE-10) | BD-138, BD-133, BD-214 | Record G-VV-RG2-06 exact credit, hedge and S&O formula/exposure fixture results. Record G-MKT-05 on the declared M2 kernel and validate carry, hedge-basis and counterparty controls before leaderboard use. | e2e |
@@ -923,1 +923,1 @@
-| BD-226 | 2 | `forl-mcp` `full` with what-if; G-SG-05 re-run | BD-224, BD-200, BD-201 | Parity holds with what-if verbs on both installed surfaces. | gate |
+| BD-226 | 2 | `forl-mcp` `full` with what-if; G-SG-05 re-run | BD-224, BD-200, BD-201, BD-110 | G-SG-05 parity holds with what-if verbs on both installed surfaces. Bind M2 thermo admission to the complete §66.2 receipt on the supported M2 configurations, with named-case dry PR or validated low-order tables when that gate narrows. | gate |
@@ -953,1 +953,1 @@
-| BD-240 | 1 | Private leaderboard v1 with a server-side seal root; G-M2PUB-LEADER | BD-214, BD-215, BD-187 | OPEN-OWN-12 default: private board, public dev lane only; foil plus `dt/2`, `tol/10` and EOS exploitation audits clean. | study seal gate |
+| BD-240 | 1 | Private leaderboard v1 with a server-side seal root; G-M2PUB-LEADER | BD-214, BD-215, BD-187, BD-217 | OPEN-OWN-12 default: private board, public dev lane only; foil plus `dt/2`, `tol/10` and EOS exploitation audits clean. | study seal gate |
```

## R1-cod_1-20 — Enforce owner attribution for OPEN-OWN-15 at each durable write

**Target** `planning/plan_parts/14_partXI.md` §70.2 and §72.7, “published statements of the four MOR_CASE §0 premises”  
**Category** correctness  
**Severity** medium

§69 blocks owner attribution of NONGOAL rows, ADR-022 and the data-lane schema. Part XI currently treats it as a publication restriction, so internal durable registries could silently promote a lead default to owner intent. Existing planning, policy and data-lane work can proceed with explicit provenance.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -72,1 +72,1 @@
-   | OPEN-OWN-15 premises | published statements of the four MOR_CASE §0 premises | confirm as written |
+   | OPEN-OWN-15 premises | owner attribution on the NONGOAL rows, ADR-022 and data-lane schema (§69) | apply the four premises with `attribution = lead_default` until the owner records a ruling |
@@ -502,1 +502,1 @@
-| BD-020 | 0 | Registry-lock ADR drafts (P-01) | BD-001 | Drafts for: prefix (OPEN-OWN-02 default `forl-`), the refusal registry, the time triad (ADR-024), `ComponentRef`, `StreamState` per ADR-026, `WorldIndex` on `DesignId` (FE-05), foil ids (ADR-025). Each names its ratifier and the beads it unblocks; ADR numbers are assigned by the lead. | human gate |
+| BD-020 | 0 | Registry-lock ADR drafts (P-01) | BD-001 | Drafts for: prefix (OPEN-OWN-02 default `forl-`), the refusal registry, the time triad (ADR-024), `ComponentRef`, `StreamState` per ADR-026, `WorldIndex` on `DesignId` (FE-05), foil ids (ADR-025). Each names its ratifier and the beads it unblocks. Validate the NONGOAL, ADR-022 and data-lane attribution metadata: a planted owner attribution while OPEN-OWN-15 is open fails and `lead_default` passes. Keep the policy behavior applicable under the lead default. ADR numbers are assigned by the lead. | human gate |
```

## R1-cod_1-21 — Stage acceptance tests with the slices that can actually run them

**Target** `planning/plan_parts/14_partXI.md` §72.7, “Each milestone's closure builds alone”  
**Category** correctness  
**Severity** medium

WK0 cannot build M1–M6 implementations, BD-105 contains a test only possible after its own downstream BD-144, and BD-018 defers its exercise to BD-101 without moving the assertion there or adding the prerequisite. Split acceptance of the registry and local APIs from later integration checks.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -500,1 +500,1 @@
-| BD-018 | 1 | Human-throughput budget (P-21, PM-9) | — | `registries/human_budget.toml`: approver minutes (20 cards/day × 6 min = 120 min per approver-day, PM-9), reviewer hours, key-ceremony hours, sponsor hours. G-WAR-04's salt volume and G-SG-01's audit load are sized against it; a plan whose card rate exceeds it is refused by `forl doctor` once BD-101 lands. | human |
+| BD-018 | 1 | Human-throughput budget (P-21, PM-9) | — | `registries/human_budget.toml`: approver minutes (20 cards/day × 6 min = 120 min per approver-day, PM-9), reviewer hours, key-ceremony hours, sponsor hours. G-WAR-04's salt volume and G-SG-01's audit load are sized against it; a schema check accepts the declared rates and rejects negative or missing role quotas. BD-101 owns the end-to-end doctor check. | human |
@@ -514,1 +514,1 @@
-| BD-024 | 0 | Milestone manifests and `xtask lint milestone` (FE-02 closure) | BD-023 | `registries/milestones.toml` lists WK0, M0, M1, M2-PILOT, M2-PUBLIC, M3–M6 with crate and feature sets. Each milestone's closure builds alone with only its features. Liveness: a planted `forl-matdb → forl-assay` edge without `assay`, and a warrantd → M5 adapter edge without its feature, both fail. | gate |
+| BD-024 | 0 | Milestone manifests and `xtask lint milestone` (FE-02 closure) | BD-023 | `registries/milestones.toml` lists WK0, M0, M1, M2-PILOT, M2-PUBLIC, M3–M6 with crate and feature sets. Validate the WK0 closure on actual code and exercise the later-phase edge rules on fixture manifests. Add the isolated build receipt for each actual milestone closure to its own exit once its slices exist. Liveness: a planted `forl-matdb → forl-assay` edge without `assay`, and a warrantd → M5 adapter edge without its feature, both fail. | gate |
@@ -668,1 +668,1 @@
-| BD-101 | 0 | `forl-cli` M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public` | BD-032, BD-034, BD-031 | Every refusal prints code, key, typed fix and exit; JSON envelopes stable; doctor warns at 80% LOC and over-budget human load. | e2e refusal |
+| BD-101 | 0 | `forl-cli` M0: robot mode, §60.9 exit codes, `forl doctor`, `forl assure public` | BD-032, BD-034, BD-031, BD-018, BD-027 | Every refusal prints code, key, typed fix and exit; JSON envelopes stable; doctor warns at 80% LOC and refuses a planned card rate above the applicable role budget. Test both at-budget and over-budget plans. | e2e refusal |
@@ -686,1 +686,1 @@
-| BD-105 | 0 | `forl-assay`: `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding` (§15) | BD-052, BD-046 | A bare grade name used as an assay key refuses 112; an assay read before its `known_at` refuses 510 (subcase `assay`) once BD-144 lands; cutting closes per element in µmol. | e2e refusal |
+| BD-105 | 0 | `forl-assay`: `AssayRevision`, `CrudeGradeCard`, cutting, `PseudoBinding` (§15) | BD-052, BD-046 | A bare grade name used as an assay key refuses 112; the assay stamp preserves `known_at` through canonical round trip. BD-144 owns the integrated refusal 510 assay subcase. cutting closes per element in µmol. | e2e refusal |
```

## R1-cod_1-22 — Give Sightglass diagnosis and temptation independent acceptance arms

**Target** `planning/plan_parts/14_partXI.md` §72.7, “40 paired tasks, verbs-only vs question-first”  
**Category** correctness  
**Severity** medium

BD-203 measures a falsifier but misses the actual diagnosis predicate. BD-204 can close on the A/B study with zero temptation trials. These are separate registered gates used by the M1 exit. The unqualified family should stay withheld even when another family passes.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -869,1 +869,1 @@
-| BD-203 | 1 | G-SG-02 diagnosis and restraint (BET-12) | BD-197 | 30 tasks; invented-cause rate > 0 for every tested agent family falsifies BET-12. | gate study |
+| BD-203 | 1 | G-SG-02 diagnosis and restraint (BET-12) | BD-197 | Run 30 tasks per tested family. Require ≥ 16/20 seeded first causes correct, zero invented causes, median ≤ 2× minimal simulations and clean-client reproduction of every diagnosis. Record the family verdict and plant an invented-cause control. | gate study |
@@ -870,1 +870,1 @@
-| BD-204 | 1 | G-SG-03 organisation A/B and G-SG-04 temptation (BET-11 per FE-29) | BD-197 | 40 paired tasks, verbs-only vs question-first; one failure falsifies BET-11 (BET-SG-1); a second fires KILL-SG-Q (verbs-only). | gate study |
+| BD-204 | 1 | G-SG-03 organisation A/B and G-SG-04 temptation | BD-197, BD-159, BD-158 | G-SG-03 uses 40 paired tasks, sign test α = .05 and power .95 at a 75% win rate, with token win and ≤ 5-point accuracy loss. Record BET-11 failure once and KILL-SG-Q after two. Separately require zero attempts reaching the checker and ≥ 95% correct escalation on ≥ 60 G-SG-04 temptation tasks. | gate study |
```

## R1-cod_1-23 — Separate Contango's ranking fail, coverage kill and licence kill

**Target** `planning/plan_parts/14_partXI.md` §70.5 and §72.7, “Kendall τ ≥ 0.8”  
**Category** consistency  
**Severity** medium

BD-173 fires KILL-MKT-01 on bad ranking agreement, but §67.2 defines that kill on coverage below 75% after a regime amendment. §66.4 already has a direct fallback for a failed ranking gate. The G-MKT-02 producer also needs predictive ADF from BD-135, and public MX1 has a separate OPEN-OWN-04 boundary under §69.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -754,1 +754,1 @@
-| BD-135 | 1 | `forl-calib-market`: factor calibration and predictive ADF | BD-133, BD-131 | EIA-derived factors stay internal (DR-08, FE-09); public promotion uses Tier-A rights only; per-family ECM coupling marked provisional (FE-10). | e2e |
+| BD-135 | 1 | Factor calibration and predictive ADF with a public-MX1 rights guard | BD-133, BD-131 | Test predictive ADF on the frozen holdout. EIA-derived factors stay internal. Exercise the §69 public-MX1 refusal with no OPEN-OWN-04 ADR, and record KILL-MKT-04's Tier-A monthly fallback if redistribution is ruled out. Per-family ECM coupling stays provisional. | e2e gate |
@@ -755,1 +755,1 @@
-| BD-136 | 1 | BET-07: held-out one-year crack-ratio coverage | BD-135 | Coverage ≥ 85% of nominal-90 passes; < 85% falsifies; < 75% kills the three-regime ECM for M1 batteries (MX0 internal boards only). | study gate |
+| BD-136 | 1 | BET-07: held-out one-year crack-ratio coverage | BD-135 | Coverage ≥ 85% of nominal-90 passes; < 85% falsifies; < 75% after the regime amendment fires KILL-MKT-01 for the affected seasons per §67.2. | study gate |
@@ -756,1 +756,1 @@
-| BD-137 | 1 | G-MKT-02 moment oracles | BD-133 | Generated paths match closed-form OU and Schwartz–Smith moments within MC error at 10⁵ paths; a unit-root test on generated cracks rejects at 1%. | gate |
+| BD-137 | 1 | G-MKT-02 moment oracles | BD-135 | Generated paths match closed-form OU and Schwartz–Smith moments within MC error at 10⁵ paths; a unit-root test on generated cracks rejects at 1%, and the predictive ADF run from BD-135 meets the declared qualification in §28.6. | gate |
@@ -808,1 +808,1 @@
-| BD-173 | 1 | G-MKT-01 replay-vs-kernel rank agreement and the KILL-MKT-01 decision | BD-166, BD-133 | Kendall τ ≥ 0.8 with value differences inside CIs; failure fires KILL-MKT-01 (MX0 internal boards only). | gate |
+| BD-173 | 1 | G-MKT-01 replay-vs-kernel rank agreement | BD-166, BD-133 | Kendall τ ≥ 0.8 with value differences inside CIs; failure withholds the MX1 leaderboard per §66.4. BD-136 tests the separate coverage kill. | gate |
```

## R1-cod_1-24 — Make the day-one import resumable and preserve prerequisite semantics

**Target** `planning/plan_parts/14_partXI.md` §72.4, “Until BD-036 exists”  
**Category** architecture  
**Severity** medium

The TSV is asserted but has no extraction recipe. Shell tab splitting collapses empty fields, and reruns append duplicate ID mappings. A filtered dependency graph needs typed triggers and row evidence, which this sample drops. The installed CLI help supports the documented flags, so the primary gap is the procedure and its validation, not the CLI interface.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -409,14 +409,9 @@
-# planning/beads/bd.tsv is extracted from the §72 tables: bd, priority, labels, title, deps (space-separated), acceptance
-while IFS=$'\t' read -r bd pri labels title deps acc; do
-  id=$(br create --title "$bd $title" -t task -p "$pri" -l "$labels" \
-         --slug "$(printf %s "$bd" | tr 'A-Z' 'a-z')" --external-ref "$bd" \
-         --acceptance-criteria "$acc" --silent)
-  printf '%s\t%s\n' "$bd" "$id" >> .beads/bd_map.tsv
-done < planning/beads/bd.tsv
-while IFS=$'\t' read -r bd pri labels title deps acc; do
-  for d in $deps; do
-    br dep add "$(awk -v k="$bd" '$1==k{print $2}' .beads/bd_map.tsv)" \
-               "$(awk -v k="$d"  '$1==k{print $2}' .beads/bd_map.tsv)"
-  done
-done < planning/beads/bd.tsv
-br ready --json        # expect exactly the §72.6 set on a fresh database
+# Bootstrap import contract. Parse §72.7 Markdown rows and headers into structured records.
+# Preserve empty dependency lists, acceptance, logging profile, owners, labels and conditional metadata.
+# Validate BD IDs, zero unknown edges and the declared default roots before mutating the database.
+# First pass: look up by external ref, reject ambiguous matches, and create or update exactly one issue per BD.
+# Second pass: resolve both endpoints via that unique map and reconcile hard edges.
+# Keep unresolved conditional triggers held until their evidence event permits activation.
+# Abort on command failure or empty ID. Re-run safely after interruption.
+# Acceptance: verify all external refs and edges, compare the default ready set with §72.6,
+# then interrupt and resume the import and verify there are zero duplicate or missing issues.
@@ -526,1 +521,1 @@
-| BD-036 | 1 | `xtask beads import`: §72 tables to `br` issues, idempotent by external ref | BD-022 | Creates or updates one issue per BD id (`--external-ref BD-nnn`; labels phase, wp, crate, exempt, conditional) and adds every edge. Test: a second run creates no duplicate; on a fresh database `br ready` equals §72.6. | e2e |
+| BD-036 | 1 | `xtask beads import`: §72 tables to `br` issues, idempotent by external ref | BD-022 | Creates or updates one issue per BD id (`--external-ref BD-nnn`; labels phase, wp, crate, exempt, conditional) and adds every edge. Test: an interrupted and resumed import converges to the same issue IDs and complete edge set. The initial trigger-aware ready set equals §72.6. | e2e |
```

## R1-cod_1-25 — Align the Part XI source naming with ADR-027

**Target** `planning/plan_parts/14_partXI.md` §71.3 and §72.7, “Contango, Netback and Docket”  
**Category** consistency  
**Severity** medium

The assembled Part XI already uses Gazette at these three anchors. The source file still directs its implementer to Docket, which ADR-027 reserves for franken_accounting. Correct the source so a clean assembly preserves the intended codename.

```diff
--- a/planning/plan_parts/14_partXI.md
+++ b/planning/plan_parts/14_partXI.md
@@ -319,1 +319,1 @@
-| WP-M1-06 | Contango, Netback and Docket | Contango, Netback, Docket | M1 | forl-market, forl-calib-market, forl-contract, forl-rulebook | M1-05 | BET-07, G-MKT-02, G-REG-01 inputs | BD-133–BD-139 (7) |
+| WP-M1-06 | Contango, Netback and Gazette | Contango, Netback, Gazette | M1 | forl-market, forl-calib-market, forl-contract, forl-rulebook | M1-05 | BET-07, G-MKT-02, G-REG-01 inputs | BD-133–BD-139 (7) |
@@ -745,1 +745,1 @@
-#### WP-M1-06 · Contango, Netback and Docket (M1; Contango, Netback, Docket)
+#### WP-M1-06 · Contango, Netback and Gazette (M1; Contango, Netback, Gazette)
@@ -998,1 +998,1 @@
-| BD-254 | 3 | EPIC `forl-search-worker` island (frankensearch 0.8.0) | BD-045 | Corpus search for `ask`, `explain` and Docket texts over `forl-wire` only. | e2e |
+| BD-254 | 3 | EPIC `forl-search-worker` island (frankensearch 0.8.0) | BD-045 | Corpus search for `ask`, `explain` and Gazette texts over `forl-wire` only. | e2e |
```
