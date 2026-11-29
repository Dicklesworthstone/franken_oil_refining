# R1_cod_1 disposition: Part XI (§70–§72), round-1 integration

Integrator: Claude (round-1 Part XI integrator), 2026-11-28. Review: `planning/reviews/R1_cod_1.md` (25 proposals:
6 critical, 13 high, 6 medium). Binding brief: `planning/PLAN_SPINE.md` §3, §6 (ADR-018..028), §9 (FE-01..33), plus
the lead rulings on -04, -05, -25 and §60.9 as the canonical refusal registry.

**Sources edited:** `planning/plan_parts/gen_partXI/beads_a.txt`, `beads_b.txt`, `beads_c.txt`, `tmpl.md`, `gen.py`.
**Output regenerated:** `planning/plan_parts/14_partXI.md` (1,152 → about 1,400 lines). No other part file was touched.
**Backups (cp only):** `planning/plan_parts/.bak_pre_dref/14_partXI.pre_R1.md` and
`planning/plan_parts/.bak_pre_dref/gen_partXI.pre_R1/` (all five sources before any edit).

**Generator changes (gen.py).**
- Every bead now carries a pinned `id=` and ids are never renumbered. Order validation is by table position, so table
  order stays topological. Before any content change, the pinned-id generator reproduced the old file byte for byte.
- Exit beads carry `exit=<phase>`, and an `O` line lists the producers an exit *observes*: these are recorded and
  never block. A producer's `xv=` flag sets the verdict permitted at an exit: pass, scoped, decision, readout, cond,
  exit or observed. The generator renders these as §70.17 "Exit inventories (generated)".
- Each conditional bead has a `C` line naming its trigger producer(s) and the event that decides the trigger. The
  generator renders this as the trigger table under §72.2 rule 6, and it refuses a conditional bead with no `C` line.
- New lint: an acceptance that says it "requires", "consumes" or "needs" ⟦bead⟧ fails generation unless that bead
  is a graph ancestor or a trigger producer.

**New beads (next free ids, placed at their table position):** BD-280 WK0 exit (new WP-WK0-03) · BD-281 G-SUB-RESOLVE
verdict / core-closure selection · BD-282 `StreamState` freeze after OPEN-OWN-18 (conditional) · BD-283 M1 Day-clock
fork engine · BD-284 G-MKT-05 · BD-285 G-SUB-THERMO M2 arm · BD-286 production signer ceremony after OPEN-OWN-19
(conditional) · BD-287 G-M4-CALIB calibration-claim arm · BD-288 M6 exit (new WP-M6-02).

## Verdicts

| Proposal | Sev | Verdict | Reason (one line) | Beads touched |
|---|---|---|---|---|
| R1-cod_1-01 | crit | partially applied | Accepted the dead-end diagnosis. Instead of overloading G-RT-01 (BD-042), a dedicated G-SUB-RESOLVE verdict bead (BD-281) picks the direct or F-TOOL closure, matching §66.2's Fail column. INT-FS-001 is retired because it has no §66 row; the hash-leaf receipt arm was added | 028, 029, 039, 040, **281**, 041, 042, 043, 091, 094, 098, 099, 103, 104, 109 |
| R1-cod_1-02 | crit | applied | §66.4 and FE-04/05 need fresh, disjoint, server-held blocks at M1. The M1 confirmation slice now lives in BD-183 (717 checked: confirmation_block_reused, exit 6), and BD-214 extends it. BD-186 uses §67.2's named-contrast test with a BD-175 edge | 183, 186, 187, 214 |
| R1-cod_1-03 | crit | applied (+ new bead) | G-SR-TWIN exists (§24, M1 gym arm + M2 what-if arm). The fork engine became its own bead (BD-283, `forl-world` `fork`) rather than being buried in a perf gate. BD-151 gained a `world` edge so it can run the twin test over the actual RPC | 151, **283**, 153, 224, 213 |
| R1-cod_1-04 | crit | applied per lead ruling (goes further than the diff) | BD-242 no longer depends on the five M2′ beads or the pilot. It *observes* BD-236/237/238/239/240/241 and BD-235 and records them with their §66.5 scoped fallbacks. It requires the shared-M2 producers and records the §66.8 spending decision. BD-241 now evaluates KILL-GYM-RLREF per §67.2, separate from adoption. `deps_on_later_phase` 5 → 0 | 241, 242 (+ BD-284/285/218/219/220/226/227 added as required producers) |
| R1-cod_1-05 | crit | applied as ADR-028 (lead ruling) | BD-265 is the mechanics arm and an M4 exit item; it lost the spurious BD-239 edge. The new BD-287 is the claim arm: open, re-tested quarterly, observed by the M4, M5 and M6 exits, blocking none. OPEN-DEL-04 is closed by ADR-028, and §70.9, §70.13 and §70.14 are reworded | 265, **287**, 268 |
| R1-cod_1-06 | crit | applied (+ new conditional bead) | §69.2 blocks the freeze, conserved-column tables and admitted C0-ledger receipts. BD-059 is now the request plus guard tests, BD-125 lists BD-059 as a dependency and runs only fixtures before the ruling, and the new BD-282 performs the freeze when the owner ADR arrives | 059, 125, **282** |
| R1-cod_1-07 | high | applied (+ new conditional bead) | BD-222 is the rehearsal. The new BD-286 is the production ceremony plus slot activation after the OPEN-OWN-19 ADR. BD-234 and BD-271 depend on BD-286, while BD-257 and BD-207 reference it without a dependency edge | 207, 222, **286**, 234, 257, 271 |
| R1-cod_1-08 | high | applied | §69.2 and the D11 ruling bind G-M3-MATDB to OPEN-OWN-02 and -04. Isolated fixture ids and packs are allowed (FE-07). BD-044 now refuses 209 with a `NonCustody` result (checked in §60.9) | 044, 053, 098, 100, 238, 248 |
| R1-cod_1-09 | high | applied | BD-130 is now a readout, so a latency miss closes it and triggers BD-249. BD-249 depends on BD-097 and BD-129, with BD-097 and BD-130 as its triggers. BD-250 depends on BD-249 and checks the OPEN-OWN-17 production pass. KILL-SP-TRACT is deferred to M1+ per §67.2 | 025, 097, 130, 249, 250 |
| R1-cod_1-10 | high | applied, in generated form | Rules 1 and 6 of §70.2 and rule 6 of §72.2 were rewritten. The "generated exit table" and the trigger table are now real generator output, not only prose. BD-036 owns the scenario replays and the prerequisite lint, and gen.py lints the "requires/consumes" form | 036; all exit beads (`exit=`); `xv=` on about 50 producers |
| R1-cod_1-11 | high | applied, restructured | The WK0 exit is its own bead in WP-WK0-03 (BD-280), so BD-038 is not overloaded. The archive rule now requires one off-site copy, no counted copy on scratch, and a re-hash from a second machine (§49.7 G-DATA-SNAP-00 text). BD-021 gets a real BD-001 dependency because P-02 says "before Commit 1", which cost one root | 002, 021, 038, **280**, 104 |
| R1-cod_1-12 | high | applied | BD-245 and BD-246 now depend on BD-244. The KILL-FA-01 path yields local C0 evidence labelled "no FA certification", and an FA failure is never read as certification | 245, 246 |
| R1-cod_1-13 | high | applied | G-GYM-04 is TOST inside [−m, +m] (§66.5, DR-X3-7). G-GYM-05 counts per independent campaign (G-VV-RGX-03). BD-264 now depends on BD-262's four checks | 215, 216, 264 |
| R1-cod_1-14 | high | applied | G-SEC-02 exists (§63.9 and §66.9, "before any production site data is ingested"), and synthetic rehearsals stay allowed. BD-228/229/230 are split into G-DATA-01/02/03. BD-235 observes BD-234 instead of depending on it | 228, 229, 230, 235 |
| R1-cod_1-15 | high | applied | BD-273 no longer depends on the owner-held BD-271. Null dispatch is tested unconditionally, and routed builds get their own matrix. G-MKT-07 and the §47.6 controls are in BD-270. KILL-GYM-SEAT is evaluated separately in BD-269. On G-WAR-07: Part VI has since fixed it as G-MKT-07's liveness arm; Part X §66.9 is stale (follow-up below) | 269, 270, 271, 272, 273, 274 |
| R1-cod_1-16 | high | applied | The new M6 exit is BD-288, not the reviewer's BD-280 (id taken). BD-276 adds the C127 known-optima admission. BD-278 depends on BD-276 and BD-277, and BD-279 depends on BD-278 | 276, 277, 278, 279, **288** |
| R1-cod_1-17 | high | applied | BET-19 now has an offline-oracle M4 readout, Pending allowed, and an M5 deadline. BD-268 and BD-274 depend on BD-266. RECONV already has a fail-closed definition in Part VIII (owner records it as met against a UA-FORL ask), and BD-275 now cites it | 266, 268, 274, 275 |
| R1-cod_1-18 | high | applied after checking every code in §60.9 | 915→919 (job_budget_undeclared, exit 2). Wrong catalogue 513→915 (exit 6). 941/942/945→923/922/924. 926→934 (plan_stale). 921/922→931/932. 923→933. 924→211 `dual_unproved` on demand. 931–933→941–943. 934→944 (event_order_ambiguous). 208 added. Drafter note 113→205 fixed. Publication-guard 513 was not added to G-M0-INTEGRITY because §66.3 does not list it | 026, 033, 051, 060, 098, 103, 109, 127, 128, 129, 277; tmpl §70.4, §70.16, §72.2 r8 |
| R1-cod_1-19 | high | partially applied | Applied: rule 4, G-M1-HINDCAST-W1, the INV-WAR-03 arm at M0 (matches §66.3), and G-SUB-FA naming. The missing producers became separate beads (BD-284 G-MKT-05, BD-285 G-SUB-THERMO M2 arm) instead of riding on BD-217 and BD-226. BD-217 carries G-VV-RG2-06, and BD-240 depends on BD-284 | 084, 193, 217, **284**, **285**, 236, 240; WP-M1-11, WP-M2-01 |
| R1-cod_1-20 | med | applied | §69.2 scopes OPEN-OWN-15 to owner attribution. BD-020 now validates `attribution = lead_default` | 020 |
| R1-cod_1-21 | med | applied | Acceptance tests are staged to the slices that can run them. BD-101 now depends on BD-018 and BD-027 | 018, 024, 101, 105 |
| R1-cod_1-22 | med | applied | G-SG-02 uses its full §66.4 predicate. G-SG-03 and G-SG-04 are separate arms with per-family verdicts. BD-204 now depends on BD-159 and BD-158 | 203, 204 |
| R1-cod_1-23 | med | applied | KILL-MKT-01 is BD-136's coverage kill per §67.2, and a G-MKT-01 failure withholds the MX1 board. BD-137 depends on BD-135, citing DR-X6-10 because the reviewer's "§28.6" was not verified. BD-135 carries the public-MX1 / KILL-MKT-04 guard | 135, 136, 137, 173 |
| R1-cod_1-24 | med | applied | The bootstrap shell loop was replaced by the reviewer's idempotent import contract (the loop collapsed empty tab fields and appended duplicates). BD-036 acceptance was rewritten | 036; tmpl §72.4 |
| R1-cod_1-25 | med | applied | Gazette in WP-M1-06 and BD-254, per ADR-027. The sources now say Gazette, and the output contains 0 occurrences of "Docket" | 254; WP-M1-06 |

**Counts:** applied 22 (counting -04 and -05 as applied per lead rulings), partially applied 2 (-01, -19), adapted
in structure 1 (-11, applied with a separate exit bead). Rejected 0. Lead questions 0 new; see the notes below.

## Cross-part follow-ups (not applied; other integrators own these files)

1. **`planning/plan_parts/13_partX.md` §66.6, G-M4-CALIB (ADR-028).**
   Anchor: `| G-M4-CALIB | M4 | R | 80% interval coverage in [0.72, 0.88] over ≥ 24 resolved quarterly forecasts (B5) | forecasts keep `uncalibrated` | forl-calib |`
   Replace with two rows:
   `| G-M4-CALIB (mechanics arm) | M4 | K | Registration timestamps precede resolution; resolution sources pinned; proper-score rules fixed at registration score every resolved forecast; distinct prospective calendar quarters counted, hindcasts never; every forecast-consuming surface shows the named uncalibrated fallback (ADR-028) | M4 does not close | forl-calib |`
   `| G-M4-CALIB (calibration-claim arm) | M4 on, re-tested quarterly | R | 80% interval coverage in [0.72, 0.88] over ≥ 24 resolved prospective quarterly forecasts (B5); promotes when it passes; no phase exit depends on it (ADR-028) | forecasts keep `uncalibrated` on every consuming surface | forl-calib |`
2. **`13_partX.md` §66.9, G-WAR-07** (stale; Part VI §47.6 now defines it).
   Anchor: `| G-WAR-07 | §41 (M5 row) | M5 | — | **cited only**; no predicate in Part VI | file adapters stay off | forl-warrantd |`
   Replace: `| G-WAR-07 | §47.6 | M5 | K | Liveness arm of G-MKT-07: a planted collusive foil is flagged and an honest competitive control passes in every MX3L battery version; G-MKT-07 does not pass in a version whose G-WAR-07 fails | that version's MX3L board stays closed | forl-market |`
   (Adapter admission is G-M5-AUTH's routed-configuration matrix, Part XI BD-273.)
3. **`13_partX.md` drafter notes, the same issue.**
   Anchor: `  predicate: G-DISC (§7.4) and G-WAR-07 (§41 M5 row). Both fail closed; D2 and D9 should define them or drop them.`
   Replace: `  predicate: G-DISC (§7.4). It fails closed; D2 should define it or drop it. G-WAR-07 is defined in §47.6 (G-MKT-07's liveness arm).`
4. **`13_partX.md` §66.3, G-M0-INTEGRITY** (optional; aligns the register with Part XI BD-103 and FE-06).
   Anchor: `| G-M0-INTEGRITY | M0 | I | Changed input → 505; missing → 506; Tier C into a pack → 508; 100% typed leaf-perturbation pass; one asupersync id in `Cargo.lock` | no M0 exit | forl-ingest, forl-src, xtask |`
   Replace the predicate cell with: `Changed input → 505; missing → 506; wrong catalogue → 915 (FE-06); Tier C into a pack → 508; 100% typed leaf-perturbation pass; one asupersync id in `Cargo.lock``
5. **Assembly.** Re-assemble `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` from the regenerated `14_partXI.md`. The
   sources now say Gazette, so the assembler's Docket→Gazette keep-rule no longer has anything to rewrite in Part XI.

## Generator and checker output

```text
$ python3 gen_partXI/gen.py 14_partXI.md
beads 288 edges 681 wps 47 chain 44 roots 7
phase {'WK0': 39, 'M0': 67, 'M1': 111, 'M2': 18, 'M2-PILOT': 8, 'M2-PUBLIC': 6, 'M3': 17, 'M4': 10, 'M5': 6, 'M6': 6}
$ python3 check_beads.py        # exit 0
beads 288 edges 681 by_phase {'WK0': 39, 'M0': 67, 'M1': 111, 'M2': 26, 'M2′': 6, 'M3': 17, 'M4': 10, 'M5': 6, 'M6': 6}
dups [] unknown_deps [] cycles 0 weak_acceptance []
deps_on_later_phase 0 []
```

Before → after: 279 → 288 beads; 630 → 681 edges; 45 → 47 WPs; 8 → 7 roots (BD-021 now follows BD-001, P-02);
longest chain 38 → 44 (BD-001 → … → BD-213 M1 exit → BD-242 → M3 treasury/FA → … → BD-288 M6 exit); chain to the M1
exit 26; conditional beads 13 → 15; deps_on_later_phase 5 → 0. (check_beads counts the pilot WP under M2 because its
heading has no "(M2′)"; that only moves beads between labels and does not affect the 0.)

## Notes for the lead (no new lead questions)

- **How -04 was read.** "M2′ beads" was taken to mean WP-M2-04, the public-depth gates. The M2 exit BD-242, which is
  the M2-PUBLIC exit, now requires the shared-M2 gates: G-GYM-04/05, G-MKT-05, G-VV-RG2-06, G-SUB-THERMO M2, G-SUB-FA
  prequal, G-SR-TWIN M2 and G-SG-05. It only observes G-M2PUB-HINDCAST/-SPEC/-LEADER/-USE. Every §66.5 Fail entry for
  those four is claim-scoped, so a pending one withholds its claims and keeps running. M3 beads that consume them
  (BD-255, BD-256, BD-258, BD-279) still depend on them directly. If you meant the M2′ gates to block the exit, the
  only change is to move their keys from BD-242's `O` line back to its dependency list. They then sit in the same
  phase if WP-M2-05 is relabelled M2′.
- **RECONV.** Part VIII now defines RECONV fail-closed, so the reviewer's request for a predicate is met there.
  BD-275 cites it.

## How I rate the proposals

- **Wholeheartedly agree:** -02, -03, -04, -05, -06, -07, -08, -12, -13, -14, -15, -16, -18, -24, -25. Each fixes a
  real dependency hole or a wrong refusal family, with evidence I could check.
- **Somewhat agree:** -01, -10, -11, -17, -19, -20, -21, -22, -23, and -09. The substance is right. I changed the
  mechanism to separate beads and generated tables, or narrowed the scope: no publication-guard arm in G-M0-INTEGRITY,
  and DR-X6-10 cited instead of §28.6.
- **Disagree:** none outright. On -01, overloading G-RT-01 (Cx-freedom) with the toolchain selection, and on -19,
  putting thermo admission inside an MCP bead, were the wrong homes for right ideas; both moved to dedicated beads.
