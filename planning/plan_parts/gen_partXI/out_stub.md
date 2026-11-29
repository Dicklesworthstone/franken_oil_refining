- **Beads:** 279 (BD-001–BD-279); **edges:** 630; **cycles:** 0 (every dependency is listed earlier, so the order is a topological order); **backward-phase edges:** 0.
- **Roots (ready on day one):** 8: BD-001, BD-002, BD-014, BD-016, BD-017, BD-018, BD-019, BD-021.
- **Longest chain:** 38 beads, BD-021 → BD-028 → BD-029 → BD-030 → BD-043 → BD-046 → BD-052 → BD-054 → BD-109 → BD-111 → BD-112 → BD-120 → BD-142 → BD-144 → BD-147 → BD-149 → BD-159 → BD-160 → BD-168 → BD-169 → BD-185 → BD-186 → BD-187 → BD-240 → BD-241 → BD-242 → BD-243 → BD-245 → BD-246 → BD-259 → BD-260 → BD-261 → BD-268 → BD-270 → BD-273 → BD-274 → BD-275 → BD-276.
- **Longest chain to the M1 exit (BD-213):** 24 beads.
- **Highest fan-out:** BD-046 (`forl-claim`) blocks 19; BD-159 (`forl-gym`) blocks 16; BD-149 (`forl-world`) blocks 13; BD-002 (Durable archive store named; WK0 archive runbook) blocks 10; BD-033 (`forl-runtime`) blocks 10.
- **Priorities:** P0 136, P1 88, P2 29, P3 21, P4 5.
- **Exempt from the WIP numerator:** 25 (archive 12, blind-vintage 1, forecast 5, outreach 7); **conditional:** 13 (BD-040, BD-095, BD-228, BD-229, BD-230, BD-231, BD-232, BD-233, BD-234, BD-235, BD-249, BD-271, BD-272); **epic (split at the preceding exit):** 21.
| Phase | Beads | Range | Exempt | Conditional | Epic |
|---|---|---|---|---|---|
| WK0 | 38 | BD-001–BD-038 | 18 | 0 | 0 |
| M0 | 66 | BD-039–BD-104 | 4 | 2 | 0 |
| M1 | 109 | BD-105–BD-213 | 1 | 0 | 0 |
| M2 (shared) | 15 | BD-214–BD-242 | 0 | 0 | 0 |
| M2-PILOT | 8 | BD-228–BD-235 | 1 | 8 | 0 |
| M2-PUBLIC | 6 | BD-236–BD-241 | 1 | 0 | 0 |
| M3 | 17 | BD-243–BD-259 | 0 | 1 | 11 |
| M4 | 9 | BD-260–BD-268 | 0 | 0 | 4 |
| M5 | 6 | BD-269–BD-274 | 0 | 2 | 3 |
| M6 | 5 | BD-275–BD-279 | 0 | 0 | 3 |
| **Total** | **279** | BD-001–BD-279 | 25 | 13 | 21 |
| WP | Name | Codename | Phase | Owner crates and features | Prerequisite WPs (reduced) | Acceptance gates | Beads |
|---|---|---|---|---|---|---|---|
| WP-WK0-01 | Archive, owner packet, forecasts and outreach | Fenceline, Retain | WK0 | xtask (archive runbook), docs/owner, docs/delivery | — | G-DATA-SNAP-00 | BD-001–BD-020 (20) |
| WP-WK0-02 | Workspace skeleton and Piperack foundations | Piperack, Crosscheck | WK0 | forl-types, forl-registry, forl-runtime, forl-store, forl-src, xtask | WK0-01 | G-WS-01, INT-FS-001 | BD-021–BD-038 (18) |
| WP-M0-01 | Substrate admission | Piperack, Flange | M0 | forl-runtime, xtask | WK0-02 | G-SUB-RESOLVE (alias G-RESOLVE), INT-AS-001, G-RT-01 | BD-039–BD-042 (4) |
| WP-M0-02 | Quantities and wire | Piperack, Flange | M0 | forl-qty, forl-wire | M0-01 | G-SUB-RESOLVE (qty arm) | BD-043–BD-045 (3) |
| WP-M0-03 | Retain M0: claims and M0-FORECAST | Retain | M0 | forl-claim (forecast registrations live in claim + store) | M0-02 | G-M0-FORECAST | BD-046–BD-051 (6) |
| WP-M0-04 | Cutpoint and Tieout core | Cutpoint, Tieout, Shadow Refinery | M0 | forl-basis, forl-stream, forl-balance, forl-clock | M0-03 | C0 cross-ISA replay; R1 ADR-017 property test | BD-052–BD-061 (10) |
| WP-M0-05 | Fenceline ingest | Fenceline | M0 | forl-ingest | M0-03 | G-M0-INTEGRITY (ingest arms) | BD-062–BD-069 (8) |
| WP-M0-06 | Crosswalk, site table and fidelity | Fenceline | M0 | forl-crosswalk, forl-public (site table) | M0-05 | G-M0-CROSSWALK, G-M0-FIDELITY | BD-070–BD-078 (9) |
| WP-M0-07 | Warrant M0: invariants and key custody | Warrant | M0 | forl-warrant (`invariants`), forl-signer (`custody-proof`) | M0-03 | G-WAR-01, G-WAR-02 | BD-079–BD-085 (7) |
| WP-M0-08 | Crosscheck M0 | Crosscheck | M0 | forl-vv (`vv-m0`) | M0-04 | G-VV-RG0-*, RGR lints | BD-086–BD-093 (8) |
| WP-M0-09 | The two M0 spikes (outside the workspace) | Crosscheck, Slate | M0 | spikes/ (scratch; no production manifest) | M0-01 | GATE-SP-03 spike, BET-02, BET-06 | BD-094–BD-097 (4) |
| WP-M0-10 | Flange M0, CLI and integrity gate | Flange, Sightglass | M0 | forl-matdb (manifest), forl-fsim-worker (parity), forl-cli | M0-06, M0-08 | G-SUB-PACK (fixtures), G-M0-INTEGRITY | BD-098–BD-103 (6) |
| WP-M0-11 | M0 exit | Crosscheck | M0 | — | M0-07, M0-09, M0-10 | M0 exit record | BD-104 (1) |
| WP-M1-01 | Cutpoint II: assays, contaminants, thermo bridge | Cutpoint, Pipestill, Flange | M1 | forl-assay, forl-thermo-bridge; forl-matdb `assay` | M0-10 | G-SUB-THERMO | BD-105–BD-110 (6) |
| WP-M1-02 | Pipestill L1 world | Pipestill | M1 | forl-unitops, forl-flowsheet, forl-emissions (`co2-so2`) | M1-01 | G-SP-01, G-SP-04 | BD-111–BD-122 (12) |
| WP-M1-03 | Gantry and the C0 ledger | Gantry, Treasury | M1 | forl-tankage, forl-ledger, forl-fa-bridge (prequal) | M0-04 | G-FA (non-blocking prequal) | BD-123–BD-126 (4) |
| WP-M1-04 | Slate: plans and certified solves | Slate | M1 | forl-plan, forl-opt | M0-04, M0-09 | G-OPT (G-SUB-OPT) | BD-127–BD-130 (4) |
| WP-M1-05 | Retain M1: calibration scoring | Retain | M1 | forl-calib (`scoring`) | M0-03 | M0 forecasts scored | BD-131–BD-132 (2) |
| WP-M1-06 | Contango, Netback and Docket | Contango, Netback, Docket | M1 | forl-market, forl-calib-market, forl-contract, forl-rulebook | M1-05 | BET-07, G-MKT-02, G-REG-01 inputs | BD-133–BD-139 (7) |
| WP-M1-07 | Shadow Refinery: sealed worlds | Shadow Refinery, Shakedown | M1 | forl-gym-contract, forl-truth, forl-observe, forl-events, forl-plannermodel, forl-world, forl-scenario | M1-02, M1-03, M1-04, M1-06 | G-SP-01/03/05/06/07/08, G-REG-01 | BD-140–BD-157 (18) |
| WP-M1-08 | Shakedown core: seasons, cards, marks, casts, foils | Shakedown, Warrant | M1 | forl-gym, forl-marks, forl-baselines; forl-warrant `full` | M0-07, M1-07 | G-GYM-01/02/03/06/07, G-MKT-01/03 | BD-158–BD-175 (18) |
| WP-M1-09 | Tieout reconciliation and attribution | Tieout, Sightglass | M1 | forl-recon | M1-08 | G-M1-RECON, BET-13 fixtures | BD-176–BD-182 (7) |
| WP-M1-10 | Arena dev lane and the first claim | Shakedown | M1 | forl-arena (dev) | M1-08 | StudyDecl endpoint, first claim, G-Q001 (GATE-Q001) | BD-183–BD-187 (5) |
| WP-M1-11 | Fenceline products: archetypes, CVC, hindcasts | Fenceline, Shadow Refinery | M1 | forl-archetype; forl-public `archetype`, `recon` | M1-09 | G-M1-REVEALED-SLATE, HCW1, G-M1-ANCHOR-LIFT | BD-188–BD-195 (8) |
| WP-M1-12 | Sightglass M1: surface, CLI and minimal MCP | Sightglass | M1 | forl-surface, forl-render, forl-cli `surface`, forl-mcp (`minimal`) | M1-09 | G-SG-02..05 (staged), G-ROBOT-01, G-WAR-03 | BD-196–BD-205 (10) |
| WP-M1-13 | Crosscheck M1 | Crosscheck | M1 | forl-verify, forl-conformance, forl-vv (`vv-m1`) | M1-08 | G-VV-RG2-01, BET-15, BET-16, KILL-VV-CEREMONY | BD-206–BD-212 (7) |
| WP-M1-14 | M1 exit | Crosscheck | M1 | — | M0-11, M1-10, M1-11, M1-12, M1-13 | M1 exit record | BD-213 (1) |
| WP-M2-01 | Confirmation lane and commercial fixtures | Shakedown, Netback, Treasury, Fenceline | M2 | forl-arena `confirmation`, forl-geo-sa; forl-public `geo-sa` | M1-09, M1-10 | G-GYM-04, G-GYM-05, G-FA prequal close | BD-214–BD-221 (8) |
| WP-M2-02 | Warrant M2 and what-if | Warrant, Shadow Refinery, Sightglass | M2 | forl-signer `ceremony`, forl-warrantd (dormant), forl-dispatch-null, forl-whatif, forl-policy; forl-mcp `full` | M1-10, M1-12 | G-SG-05 re-run, BET-10 | BD-222–BD-227 (6) |
| WP-M2-03 | M2-PILOT: site shadow overlay (conditional on a signed pilot) | Tieout, Fenceline, Warrant | M2-PILOT | forl-recon `rcn0-parity`; deployment tooling | M1-11, M1-13, M2-02 | G-DATA-01..03, G-M2P-PARITY, G-M2P-FINDING, G-M2P-PROG, G-WAR-04, G-WAR-05 | BD-228–BD-235 (8) |
| WP-M2-04 | M2-PUBLIC (M2′): specialty depth, hindcasts, board | Fenceline, Shadow Refinery, Shakedown | M2-PUBLIC | forl-archetype (specialty), forl-public | M1-11, M2-01 | G-M2PUB-HINDCAST, G-M2PUB-SPEC, G-M2PUB-LEADER, G-M2PUB-USE | BD-236–BD-241 (6) |
| WP-M2-05 | M2 exit | Crosscheck | M2 | — | M1-14, M2-02, M2-04 | M2 exit record | BD-242 (1) |
| WP-M3-01 | Treasury: books, title, FA production (epic beads) | Treasury | M3 | forl-treasury; forl-world `books`; forl-fa-bridge `production` | M2-05 | G-ACC-01, GATE-M3-FA, KILL-FA-01 | BD-243–BD-247 (5) |
| WP-M3-02 | Packs, solver on measured miss, MX2 (epic beads) | Flange, Slate, Contango | M3 | forl-matdb `packs`; forl-opt `dual-simplex`; forl-market MX2 | M2-05 | GATE-M3-MATDB, G-OPT re-run, G-MKT-04 | BD-248–BD-251 (4) |
| WP-M3-03 | Gym M3, surfaces, renewables (epic beads) | Shakedown, Sightglass, Flange, Warrant, Pipestill | M3 | forl-tui, forl-search-worker, forl-gymnasium | M2-05 | G-GYM-08, G-SG-05 (three surfaces), G-WAR-06, BET-17 | BD-252–BD-258 (7) |
| WP-M3-04 | M3 exit | Crosscheck | M3 | — | M3-01, M3-02, M3-03 | M3 exit record | BD-259 (1) |
| WP-M4-01 | Integrity, reliability and marked seasons (epic beads) | Pipestill, Shakedown | M4 | forl-integrity | M3-04 | FE-21 four checks, KILL-GYM-MARK | BD-260–BD-262 (3) |
| WP-M4-02 | Scheduling (epic beads) | Slate, Gantry | M4 | forl-plan `scheduling` | M3-04 | G-M4-SCHED, KILL-M4-MILP | BD-263 (1) |
| WP-M4-03 | Revamp: capital and calibration (epic beads) | Revamp, Retain | M4 | forl-capital | M4-01 | G-CAP-01, G-M4-CAP, G-M4-CALIB, BET-19 | BD-264–BD-266 (3) |
| WP-M4-04 | People: workforce first slice (epic beads) | Shadow Refinery | M4 | forl-workforce; forl-world `workforce` | M3-04 | ADR-023 first slice | BD-267 (1) |
| WP-M4-05 | M4 exit | Crosscheck | M4 | — | M4-02, M4-03, M4-04 | M4 exit record | BD-268 (1) |
| WP-M5-01 | Whole company and regional market (epic beads) | Shakedown, Revamp, Contango | M5 | forl-world `multi-site`, `regional-market`; forl-capital `scored` | M4-05 | BET-20, KILL-GYM-SEAT, G-M5-MARKET, KILL-GYM-W3 | BD-269–BD-270 (2) |
| WP-M5-02 | Dispatch by ruling and authority at scale (epic beads) | Warrant | M5 | forl-dispatch-{etrm-file, nomination-file, lims-req, cmms-req}; forl-warrantd features | M2-03, M5-01 | G-M5-AUTH, BET-14b, KILL-M5-SCALE | BD-271–BD-273 (3) |
| WP-M5-03 | M5 exit | Crosscheck | M5 | — | M5-02 | M5 exit record, KILL-M5-SCALE | BD-274 (1) |
| WP-M6-01 | Calibrate-down and the twin of record (epic beads) | Flange, Pipestill, Crosscheck | M6 | forl-fsim-worker `l3-physics`; forl-unitops L2/L3 rungs | M5-03 | G-M6-CALDOWN, G-M6-REPLAY, G-M6-EXT, KILL-M6-L3 | BD-275–BD-279 (5) |
