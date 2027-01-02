# Changelog

This is an agent-facing history of the FrankenOilRefining (FORL) plan, its task graph and the first implementation work,
from the first research brief through 2026-12-24. Sections 1–8 are planning milestones. Sections 9 on are
WK0 beads: archive captures, the forecast ledger, the Rust workspace skeleton and its `xtask` lints, the delivery
documents, the first substrate, material-balance and unit-operation crates (sections 20, 21, 23 and 24), the
FrankenSim leaf-closure tooling (section 22), the dependency policy check (section 25), the milestone closure lint
with the workspace-lint roster (section 26), the registry parsers with the compiled owner-ruling lint (section 27),
the parallel stream's network executor and hydrogen chain with their first compile (section 28), `forl-store`'s
registry file loading (section 29), the rights layer of `forl-src` (section 30), the source catalogue (section 31), the
parallel stream's sulfur recovery (section 32), the WK0 archive types and quarantine defaults (section 33), source
vintages, the migration lock and the rest of BD-035's named tests (section 34), and the parallel stream's sulfur
treatment and fuel utilities with their first run (section 35), and the in-memory projection with rebuild parity and
the read-after-commit watermark (section 36). Sections 37 to 51 add the refusal lint and payload, the registry
lint's roster row, BD-013's arm 00a record, BD-289's durable copies, the completed ICR capture, the gate register
with L-GATE, the archive verifier, the WIP lint, BD-028's closures on both ISAs, and the FrankenSim pin move with the
first closes on independent verification (BD-004 and BD-029 in section 51). Sections 54 to 63 go by capability and cover 2026-12-04 to
2026-12-24. Section 52 closes BD-030 and turns
main's two red tests green. Each entry gives its measured result.

Scope window: project inception on 2026-11-27 (the deep-research brief) through the close-reason and dependency lints
(BD-022, BD-023), the merges of the parallel substrate stream on 2026-11-30 and 2026-12-01, and the BD-028 tooling
and x86-64 receipts, the BD-025 dependency check, the BD-024 milestone closure lint, the BD-032 registry parsers, the
parallel stream's network and hydrogen-chain commits (compiled and tested here for the first time), BD-034.2's
registry loading and BD-035's rights layer on 2026-12-01, the source catalogue and the parallel stream's sulfur
recovery the same day, and the WK0 archive types and quarantine defaults on 2026-12-02, followed the same day by
source vintages, the migration lock, the parallel stream's sulfur-treatment and fuel-utility commits, and the store's
in-memory projection, then the refusal lint and payload, BD-013's arm 00a record and BD-289's durable copies; and
on 2026-12-03 the ICR's completion, the gate register, the archive verifier, the WIP lint, BD-028's aarch64
receipts and closures, the FrankenSim pin move, and five closes on independent verification with G-WS-01's first
pass.
The first public commit was
[`d9b2636`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d9b2636f20dd5d55b7abd3f12fab70e5593848a0).

**Evidence.** The repository had no git history before that commit, and it has no version tags or GitHub Releases.
This changelog was rebuilt from:

- [`planning/plan_parts/LEAD_INTEGRATION_LOG.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/planning/plan_parts/LEAD_INTEGRATION_LOG.md),
  which records every integration ruling with measured line, bead, edge and gate counts;
- the round logs in [`planning/beads_conversion/logs/`](https://github.com/Dicklesworthstone/franken_oil_refining/tree/main/planning/beads_conversion/logs);
- the review files in [`planning/reviews/`](https://github.com/Dicklesworthstone/franken_oil_refining/tree/main/planning/reviews);
- the [`.beads/issues.jsonl`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/.beads/issues.jsonl)
  tracker;
- file modification times, which give the dates (all in 2026).

"Churn" is the share of bead description lines that changed in a round, measured by `snap.py diff` between graph
snapshots.

## Unreleased

- **Exact interval rates and generated-event guards.** `forl-clock::IntegralRate`
  integrates counts over arbitrary signed-time intervals without losing grains
  across subdivisions or overflowing absolute cumulative intermediates. The
  scheduled refinery driver now uses that shared implementation. Seven rate
  regression sources cover fractional/negative splits, extreme timestamps,
  invalid periods, output overflow and declaration identity; five additional
  native scheduling regressions cover dynamic control events, retroactive or
  replayed children, same-tick event limits and dishonest observation effects.
  Independent integer-oracle checks pass, and the native tests run in the
  workspace suite.

- **Deterministic physical scheduling (BD-060 / BD-149.2, development slice).**
  Exact fixed/civil-boundary clocks and a replay-resistant, explicitly ordered
  event queue now drive native tank/process intervals. The operational runner
  settles physics before boundary events, keeps failed work charged, rolls back
  a failed complete boundary and returns earlier accepted receipts. The new
  scheduled_dispatch example integrates actual feed quantities around a 1.5 h
  cargo/lift and 2 h mode change; its independent synthetic witness is 1540 g
  generated, 771 g lifted and 769 g retained. The native tests run in the
  workspace suite. These beads and their qualification gates stay open.

- **Owner rulings pending:** OPEN-OWN-02, 04, 15, 17, 18 and 19, and OPEN-DATA-02. See
  [`OWNER_QUESTIONS.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/planning/beads_conversion/OWNER_QUESTIONS.md).
- **Archive durable stores (BD-002, OPEN-DATA-03), owner action by 2026-12-15.** The WK0 archive runbook is
  [`docs/delivery/wk0_archive.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/docs/delivery/wk0_archive.md).
  `registries/archive_snapshots.toml` now has a `[designation]` table: the intake every capture uses, the
  OPEN-DATA-03 fail-closed default in force (decide by 2026-12-15), and no counted stores yet.
  - `forl_archive.py stores` checks a designation and refuses with 506 `scratch_store_designated` or
    `store_designation_insufficient` (exit 5). It refuses two folders on one filesystem whatever their labels say.
  - `forl_archive.py dryrun` copies one small file into each store and re-hashes it, refusing first unless the
    designation passes and every store is mounted.
  - A capture now carries the table through when it rewrites the registry.
  - Tests: `test_bd_002.py` passes 15 cases, including a two-filesystem dry run with a planted wrong copy. The BD-003
    to BD-012 archive suites pass all 151 cases.

  On the live registry `stores` refuses, because no store is designated (`evidence/BD-002/stores_check.json`). To
  close BD-002, name two operator-owned stores (independent devices, different media, one off-site) in the table, or
  rule otherwise; then mount both and run the dry run.
- **EP 724 final sweep, due in the last days of December 2026.** The first capture (see section 9) has the
  consolidated workbook through 2026-11-18. STB discontinues that spreadsheet after 2026-12-31, so run
  `scripts/e2e/bd_003_ep724.sh` once more just before then for its final edition. A rerun is a replay: it never
  rewrites the WK0-10 row.
- **ICR docket documents (BD-004): done, and BD-004 closed** on independent verification (sections 44 and 51). The
  verifier's notes on docket -0074's filing and the unlisted exclusions are on the bead for the owner.
- **Owner decision on publisher-gone files** (decide by 2026-12-24). EP 724 has 20 dead links on STB's own page, CSB
  has 6 objects its own server blocks, and the 2023 NEI has 4 TSD objects that return 404 with no Wayback copy (see
  section 13). Until you rule, all three rows stay `Partial`. See the decision calendar in
  `OWNER_QUESTIONS.md`.
- **BD-021 closed on 2026-12-03.** Its paired native week-1 receipts are x86-64 on rch `hz4` and aarch64 on the dsr
  build host `mmax`, at the same `Cargo.lock` BLAKE3 (`2636411b…`) and `nightly-2026-08-31` (`evidence/BD-021/`).
  Per owner direction, native aarch64 work runs on `mmax` through dsr. FORL still builds and tests only on rch workers
  and dsr build hosts, and all six repository workflows stay disabled. BD-022 closed the same day, and BD-023, BD-025, BD-028,
  BD-040 and BD-024 closed later that day on independent verification (section 50). BD-032's close (section 27)
  still waits on BD-031 and BD-002.
- **BD-032's open items** (section 27):
  - BD-002 has not published its standalone-check fixtures, which the byte-for-byte archive replay (X2 #33) needs;
  - the owner should choose between keeping the acceptance tests in `xtask`, where L-2 allows their file and process
    access, and narrowing L-2's test-code rule so they can run as the bead's `cargo test -p forl-registry`;
  - `forl-store`'s loader (section 29) is the first S1 caller of `forl_registry`, but xtask's `lint deps` and
    `lint milestone` still parse their registries with their own code.
- **Workspace clippy under `-D warnings` fails.** In warn mode it exits 0 with 136 warning sites at `2369d17`: 67
  were added by the parallel stream's network commits (section 28), two more by `73f002d`, and none by `forl-src`. A
  `-D warnings` run stops at forl-runtime's 12 `result_large_err` errors and forl-stream's `too_many_arguments`, so
  per-crate clippy gates are run in warn mode and the new code's own sites are counted. At `7c6106d`, xtask's
  `-D warnings` run stops first in its dependency `forl-store` (two `large_enum_variant` errors), so xtask's own
  gate runs with `--no-deps`.
- **G-WS-01 passes at WK0** (section 50). At `main` `2e5d49c` every WK0 row passes with its owner closed, under the
  registered digest `f925e612…51a0`. Each later §60.5 lint joins when its owner closes or its phase starts.
- **FrankenSim is pinned at C** (`3a08c11013`, section 50). BD-028 closed: C passes on both ISAs, while B (FS HEAD
  at the time) fails `dev_pins` and P (the previous pin) fails `transitive_core`, both on upstream gaps. BD-040's
  F-TOOL fallback closed NotTriggered for C. Adopting B, P or a later revision opens a new BD-040 scope with its own
  receipt.
- **C125 and C126 (BD-015.1).** The WK0 long-horizon F9 entries need a resolver before they can be registered. No
  source in the plan's registry resolves them, and the forecast body requires an `SRC:` id. Two ways forward: classify
  a source row (vendor GA release notes for C126; operator or regulator disclosures for C125), or rule a schema
  extension for protocol-resolved questions. C126 also needs its qualifying-release rule and one point probability
  frozen; the plan's bound is p ≥ 0.70. BD-015.1 blocks the WK0 exit review.
- **What binds an acceptance to its gate predicate (L-PRED).** Of the 317 label-to-predicate pairs on the tracker,
  161 bead texts quote the registered predicate verbatim and 156 do not. The owner should rule whether an acceptance
  binds by verbatim quote or by digest citation. Until then L-PRED checks only a `GateRunRef`'s digest and arm
  (section 46).
- **The WIP lint's allocation source (BD-037).** The plan leaves the allocation log's source open ([U]). The owner
  or lead declares it, for example `br` claim intervals for agent-hours and runner-neutral job receipts for compute.
  Until then no real week can be measured (section 48).
- **The refusal lint's raiser findings (BD-031).** Rows 116 and 941–944 are registered at `9572684`, so
  `live_tree_registration_is_clean` passes again. Their fixes are provisional, because §60.9 names none. `lint
  refusals` (INV-OWN-07) still reports 157 findings, in 32 (code, raiser) groups: the parallel stream's crates raise
  codes registered to other owners. The BD-031 record asks for six rulings: 101–103 outside `forl-balance` (81
  findings), 902 in domain crates (36), 924 outside the thermo bridge (24), 104/105 (5), 106 (6), and five singles.
  For each group, the ruling is to register the crate as a raiser or to re-code the variant (section 52).
- **`cargo fmt --check` fails on the workspace** at `25f1337`, on 69 files from the parallel stream. xtask's files pass.
- **The first forecasts resolve soon** (section 16). F1 and F2 resolve on the WPSR of 2026-12-16. F3 resolves on
  the first CER update containing the week ending 2026-12-15. If CER updates before the declared cutoff, record it
  with `wk0_registrations.py first-availability`. Each new weekly round must be registered and stamped before its
  valid-time start. F5 (FIRMS) needs an operator-owned map key, which is tied to an e-mail address.

---

## Version Timeline

There are no tags or releases. Every row is a planning milestone.

| Milestone | Kind | Date | Summary |
|---|---|---|---|
| Research and framing | Milestone (untagged) | 2026-11-27 | Deep research, reports R1–R6, a modes-of-reasoning analysis with 137 audited claims, a Brenner session and an idea pass |
| Plan v0.1 | Milestone (untagged) | 2026-11-27 | 15 part drafts (D1–D15) assembled against the spine. Validation found 279 beads, 630 edges and 0 cycles |
| Review R1 | Milestone (untagged) | 2026-11-28 | Claude, Codex and Gemini reviews; ≈ 2,680 changed lines, structural |
| Review R2 | Milestone (untagged) | 2026-11-28 | 3,156 changed lines; plan at 19,535 lines with 338 beads and 957 edges |
| Review R3 | Milestone (untagged) | 2026-11-28 | 2,507 changed lines; 20,278 lines, 347 beads, 1,024 edges and 228 gates |
| Review R4 | Milestone (untagged) | 2026-11-28 | 1,568 changed lines; 20,760 lines and 1,051 edges |
| Review R5 | Milestone (untagged) | 2026-11-28 | 1,019 changed lines; no new crate, phase, gate or code was proposed, so the internal review loop reached steady state |
| External deep review (EDR) | Milestone (untagged) | 2026-11-28 | 93 findings and tracks A01–A12; 7,252 changed lines; 25,869 lines, 377 beads, 1,206 edges and 240 gates |
| Beads stage 1 | Milestone (untagged) | 2026-11-28 | The §72 tables imported into `br`: program, phase and WP epics plus 377 plan beads |
| Beads stage 2 | Milestone (untagged) | 2026-11-28 | Every bead elaborated into a self-contained work order; large beads split into children; churn 87.97% |
| Polish P1 | Milestone (untagged) | 2026-11-29 | Polish plus rulings S1–S5; churn ~2%; about 310 plan errata applied |
| Polish P2 | Milestone (untagged) | 2026-11-29 | 15 thematic slices over 605 beads; churn 15.69% |
| Rulings P2R | Milestone (untagged) | 2026-11-29 | Rulings on P2's questions and requests; churn 1.81%; 110 plan errata applied |
| Polish P3 | Milestone (untagged) | 2026-11-29 | 16 crate slices; 102 cross-slice requests, all applied; churn 7.75%; 626 issues |
| Rulings P3R | Milestone (untagged) | 2026-11-29 | About 224 rulings and about 95 plan errata; lead decisions P3-L1 to P3-L5; churn 1.88%; 633 issues |
| Cross-model X1 | Milestone (untagged) | 2026-11-29 | Codex and Gemini reviewed 112 critical-chain and exit beads: 84 findings, 70 confirmed, 14 partly, 0 rejected; churn 1.35% |
| Cross-model X2 | Milestone (untagged) | 2026-11-29 | Codex reviewed the other 524 beads: 660 findings, 639 confirmed, 20 partly, 0 rejected; 22 plan errata; churn 2.90% |
| WK0 captures: EP 724, CSB, CEC Fuels Watch, GHGRP and the ICR | Milestone (untagged) | 2026-11-30 | First implementation work: BD-003 captures STB EP 724 (6,516 of 6,536 files, 1.43 GB) and BD-009 crawls the CSB corpus (134 of 134 investigations, 1,377 files, 1.15 GB), both `Partial` on publisher-side gaps; BD-011 captures the CEC Fuels Watch workbook with its north/south split and BD-005 the GHGRP Y/C/P/MM panel for RY2010–2023 plus the EIP FOIA RY2024 set (both `Captured`, closed); BD-004 archives the 2011 Refinery ICR and verifies all 211 Access tables with two independent extractors (`Partial` on 11 docket documents awaiting API quota) |
| WK0 captures, second wave: TRI, the Canada/assay corpora, CESER SitReps and the EIA Atlas mirrors | Milestone (untagged) | 2026-11-30 | BD-006 archives the TRI Basic Data and Basic Plus files for RY1987–2024 (88 files, 4.77 GB, `Captured`, closed) with the refinery subset kept as a query; BD-012 archives the SPR assays, the ECCC oil database, COA and six StatCan legacy tables as one four-part row (`Partial` on one bot-checked viewer page); BD-010 archives 222 DOE CESER hurricane SitReps with printed issue stamps (`Captured`, closed); BD-008.2 judges 252 ArcGIS Online copies of the withdrawn EIA Atlas layers and freezes 18; the shared base check learns to refuse bytes that are not what their name says |
| WK0 forecast-ledger skeleton | Milestone (untagged) | 2026-11-30 | BD-014 declares the WK0 forecast ledger's format and builds the ledger tool: canonical bodies with domain-separated BLAKE3 ids, a hash chain, RFC 3161 receipts from DigiCert and FreeTSA, an independent stdlib verifier checked against the pinned OpenSSL, the counting rule and write-once admission envelopes. A live sample registration counts with two independent receipts, and one with a token withheld does not |
| Owner-ruling registry and packet | Milestone (untagged) | 2026-11-30 | BD-001 makes `registries/owner_rulings.toml` the single home of owner-ruling state: 27 rows, each default bound to a digest and in force until an ADR. It generates the owner packet and the WK0 blocker rendering from it, and records the packet's delivery to the owner before Commit 1 (P-02) |
| The 2023 NEI archive | Milestone (untagged) | 2026-11-30 | BD-007 archives the 2023 NEI point files and their documentation as WK0-04: 276 objects, identical bytes on three runs, and `SOURCE_GONE` plus the Wayback mirror tried for four TSD objects that EPA serves as 404 (`Partial`) |
| Commit 1: the Rust workspace | Milestone (untagged) | 2026-11-30 | BD-021 adds the six-crate Cargo workspace with one asupersync pin, the provisional nightly toolchain, the `$BUILD_SSD` target directory, the `xtask` L-11 unsafe lint and the `forl.receipt.v1` week-1 receipt tooling |
| Registry-lock ADR drafts | Milestone (untagged) | 2026-11-30 | BD-020 drafts the seven registry-lock ADRs from the plan text, unnumbered and unfrozen, and records premise attribution as `lead_default` while OPEN-OWN-15 is open, with a check whose planted owner attribution fails |
| First public forecast registrations | Milestone (untagged) | 2026-11-30 | BD-015 stamps the KILL-RET-LEDGER pre-registration with two TSAs, then registers 14 frozen questions with 25 companion baselines. That makes 14 counted, uncalibrated `Forecast`-class entries across F1, F2 and F3, each with two verified receipts and the public commit [`3e0dc35`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3e0dc3584017a23aafe7bc33a01cbc917eab20b7) |
| Delivery documents | Milestone (untagged) | 2026-11-30 | BD-019 publishes the "already answered" watch list (closed). BD-018 adds the human-throughput budget, BD-342 the 45-row OPEN-DATA-02 counsel packet and BD-016 the pilot outreach packet, each checked against its registry and open on an owner action |
| Close-reason lint and the certificate fix | Milestone (untagged) | 2026-11-30 | BD-022 makes the close-reason policy an `xtask` lint with close-time receipts, re-verification of the 10 earlier closes and a CI merge check. The re-verification found that 91 public TSA certificates were gitignored, so the forecast receipts did not verify from a clone; they are now committed |
| Crate registry and dependency lint | Milestone (untagged) | 2026-11-30 | BD-023 transcribes the §60.3 crate table into `registries/crates.toml` (75 rows) and adds `xtask lint deps` (L-1, L-2, L-4): the live workspace passes, and 22 planted graphs each fail on their named rule |
| Parallel substrate stream merged | Milestone (untagged) | 2026-11-30 | 44 commits pushed in parallel: the `forl-types` codec, IDs, stamps and refusal catalogue; the `forl-store` CAS and journal; `forl-runtime` budgets; the material crates; and forecast and archive hardening. They are merged with the lint work: 274 workspace tests pass, and the §60.3 erratum E-WK0-01 clears the two crate-table findings |
| First unit operations | Milestone (untagged) | 2026-11-30 | 21 more parallel commits: `forl-unitops` (the atmospheric cut kernel, VDU wash-zone carryover, draw fitting from reflux and pumparound duty, an hourly atmospheric-to-vacuum train), `forl-qty` with Lee–Kesler vapor pressures and P–T flashes, the TBP grids, and origin tracking through blends and splits. After the fmt fix and §60.3 erratum E-WK0-02, 340 workspace tests pass |
| FrankenSim leaf-closure tooling | Milestone (untagged) | 2026-12-01 | BD-028 adds the receipt that checks the 13 imported FrankenSim crates with `cargo test` on `nightly-2026-08-31`, native aarch64 and x86-64, at one revision. The verifier refuses 25 planted manifests by name. x86-64 receipts: FrankenSim HEAD fails only on an upstream `fs-vvreg` ledger gap, the `forl-types` pin `9864034` fails an `fs-thermochem` test fixed upstream later, and `3a08c11013` passes all 13 crates. No aarch64 receipt yet |
| Heat, flashes and the desalter | Milestone (untagged) | 2026-12-01 | 8 more parallel commits: caloric enthalpy on actual inventories, flash energy receipts, bounded pressure–enthalpy flashes, exchanger heat recovery with fouling laws, furnace fuel from total enthalpy, and the desalter. 382 workspace tests pass after the merge; workspace clippy warnings rose from 26 to 60 |
| Gas plant, exact reactions and HDS | Milestone (untagged) | 2026-12-01 | 4 more parallel commits: Kremser absorbers, Fenske–Underwood–Gilliland columns and gas-plant routing, exact reactions between oil-cut atoms and molecules, and a bounded hydrotreater. After the fmt fix, §60.3 erratum E-M1-01 (`forl-unitops → forl-basis`) and one clippy fix, 424 workspace tests pass |
| Dependency policy check | Milestone (untagged) | 2026-12-01 | BD-025 adds `xtask check-deps`: the L-5 and INV-WAR-5 crate and feature bans, `chrono`/`time` in dependencies and public APIs, the L-10 one-package-id and one-FrankenSim-revision rule, and the FE-17 allow-list (`deny.toml`, `registries/deps_allowlist.toml`). The live workspace passes at three targets; 33 planted fixtures each fail on their named rule |
| Milestone closure and the lint roster | Milestone (untagged) | 2026-12-01 | BD-024 adds `registries/milestones.toml` (nine milestones from §60.4), `xtask lint milestone` (the per-milestone closure over the manifests, plus the WK0 isolated build) and one roster of the workspace lints. `xtask lint all --gate G-WS-01` runs every lint online at WK0 and writes the gate's `GateRunRef`, whose predicate digest stays pending until BD-086. The live workspace passes at every milestone; 15 planted milestone fixtures and 9 planted G-WS-01 runs each fail on exactly their expected findings or rows |
| Registry parsers | Milestone (untagged) | 2026-12-01 | BD-032 fills the `forl-registry` skeleton: typed parsers, bytes in, for all twelve registries, the §60.9 id grammar, phase hydration and the 902 `registry_load_rejected` refusal, with BD-001's Day-1 owner-ruling check compiled in and `xtask lint registries` as the CI entry. 120,000 fuzzed inputs (10⁴ per registry) give typed errors and no panic, and the Day-1 replay matches the standalone checker on 8 fixtures |
| Network execution and the hydrogen chain | Milestone (untagged) | 2026-12-01 | 14 parallel commits, pushed uncompiled: plant energy audits, the `forl-flowsheet` recycle executor with exact tear closure, flash and HDS network kernels, automatic tears, hydrogen-limited HDS, PSA, SMR with shift, amine contact, and the `hydrogen_recycle` and `hydrogen_production` examples. After two borrow fixes, one syntax fix and rustfmt, `main` compiles again at `522829d`, and all 706 workspace tests pass |
| Registry file loading | Milestone (untagged) | 2026-12-01 | BD-034.2, partial: `forl-store` reads `registries/*.toml` for `forl-registry`'s parsers, refuses a missing file with 506 and relays a parser rejection as 902 |
| Rights layer | Milestone (untagged) | 2026-12-01 | BD-035, partial: `forl-src`'s licence obligations, lane admission, monotone derivation, publication check and affirmative use grants, raising 508, 509, 513 and 514 |
| Source catalogue | Milestone (untagged) | 2026-12-01 | BD-035, partial: `registries/sources.toml`, 242 RR5 rows imported mechanically with Appendix I's D10-v2 rights; its strict `forl-registry` schema, its load through `forl-store` and `SourceCatalog` in `forl-src`, with 508 `UncataloguedSource` |
| Claus sulfur recovery and oxidation | Milestone (untagged) | 2026-12-01 | 3 parallel commits, pushed uncompiled: oxygen-limited oxidation, staged Claus recovery and a five-unit sulfur flowsheet; merged, rustfmt-ed and run for the first time here, 42 tests passing and the nominal 96.85% recovery reproduced exactly |
| WK0 archive types and quarantine defaults | Milestone (untagged) | 2026-12-02 | BD-035, partial: §49.7's `ArchiveSnapshot` types decoded from `registries/archive_snapshots.toml`, every archived source checked against the catalogue, and the quarantine-capture default grant for the 72 unknown-terms rows |
| Vintages and the migration lock | Milestone (untagged) | 2026-12-02 | BD-034.2 and BD-035, partial: append-only source vintages in `forl-store`, recorded through the catalogue with their rights; §62.1's migration lock with 304 `freeze_without_ruling` and 502 `schema_change_without_migration`; the parser-token parity test and the last plan-named BD-035 tests. 925 workspace tests pass |
| Sulfur treatment and fuel utilities | Milestone (untagged) | 2026-12-02 | 7 parallel commits, pushed uncompiled: tail-gas hydrogenation, sour-water stripping and amine regeneration, a 13-unit sulfur-treatment network with acid-gas return, fuel-gas combustion, fuel dispatch with fired heating, and PSA tail gas to heating and flaring. All 115 of their tests passed on the first build, and the example runs reproduced every value derived beforehand |
| The in-memory projection | Milestone (untagged) | 2026-12-02 | BD-034.2, partial: `forl-store`'s `Projection` trait and in-memory index, rebuilt from the log with a canonical digest; a parity check that names the first differing table and key; as-of replay; reads between acknowledgement and publication replay the acknowledged tail. 932 workspace tests pass |
| The refusal lint | Milestone (untagged) | 2026-12-02 | BD-031, partial: `xtask lint refusals` (INV-OWN-07) checks every refusal code, subcase and raiser in the crates against `registries/refusals.toml`, the catalogue's freshness and the registry's clamp and exit-family rules; the 13 §60.9 rows the material crates already return are registered. The live tree fails it on 93 raiser sites, which wait on a ruling |
| The refusal payload | Milestone (untagged) | 2026-12-02 | BD-031, partial: `forl-types` gains the §41.8 `RefusalPayload`, `Fix`, `ActionCall`, `NextAction` and `SubcaseKey` with a strict std-only JSON reader and writer and a canonical form; the four §41.8 payloads parse and re-render; BD-029 errors convert with their registered remedy, and 511 waits on BD-196.3's routes |
| The registry lint through the loader | Milestone (untagged) | 2026-12-02 | BD-034.2 and BD-032: `lint registries` reads registry files through `forl-store`'s loader, so a missing file is the store's registered 506 instead of a code written out in xtask; the first binary-level test of the lint |
| The §60.9 P1 refusal rows | Milestone (untagged) | 2026-12-02 | BD-031: the catalogue gains 21 rows and 46 subcases (every P1 row but one, the named main-table subcases, the out-of-cell raise sites); row 112's remedy follows its §41.8 payload; a plan-reading conformance test |
| The registry lint in the roster | Milestone (untagged) | 2026-12-02 | BD-032: `lint registries` gets a roster row outside G-WS-01, so a bare `lint all` runs it; `lint all --inputs` passes the planning stand-in through |
| Refinery world operations | Milestone (untagged) | 2026-12-02 | 30 parallel commits from [`bac8b91`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/bac8b915f815d5f78960d355ed813228a71b5d80) to [`ee1c86e`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/ee1c86e42d4b6cc370c4cd18f16c0259462c4fcc): a new `forl-world` crate that settles cargo, stock transfers, blends and operating-mode changes atomically; exact tankage stock and blends; steam, cooling, wastewater and sour-water units coupled to plant streams; hydrogen dispatch, L1 reformer hydrogen and coke; emissions periods. Recorded from the commit subjects; these notes did not build them |
| The G-DATA-SNAP-00 arm 00a record | Milestone (untagged) | 2026-12-02 | BD-013, partial: `forl_archive.py record` judges the ten WK0 rows together and writes the arm 00a record (two counts with denominators, the SOURCE_GONE, Partial and lost lists, the EP 724 deadline, the scoped verdict). The live census is refused: 9/10 accounted for, 4/10 archived, no store designated |
| Durable copies of the WK0 captures | Milestone (untagged) | 2026-12-03 | BD-289, partial: `forl_archive.py copy` copies each capture into the designated stores through a verified, no-replace publish, with `tu` parts in an owner-only subtree, re-hashes from each store and appends only `stores`. No store is designated yet, so the live run refuses before any copy |
| The ICR is captured | Milestone (untagged) | 2026-12-03 | BD-004: the third resume brings the last five docket documents with `DEMO_KEY`, so WK0-01 is `Captured` with 269 files; BD-013's census now counts 5 of 10 rows archived |
| The gate register | Milestone (untagged) | 2026-12-03 | BD-086, partial: `registries/gates.toml`, 252 rows generated from §64.5, §66 and §70.17 with one predicate digest per gate and 126 arms; its typed `forl-registry` schema; the registered digests in BD-013's and BD-038's records |
| L-GATE | Milestone (untagged) | 2026-12-03 | BD-086, partial: `xtask lint gates` checks every gate and arm against the tracker's `gate:` labels (0 findings over 323 targets), and `lint gate-ref` checks a `GateRunRef`'s arm |
| The archive verifier | Milestone (untagged) | 2026-12-03 | BD-038, partial: `xtask archive verify` re-hashes every WK0 object in every designated store from a second machine and writes arm 00b's receipt only when all ten rows pass; the live register is refused, because no store is designated |
| The WIP lint | Milestone (untagged) | 2026-12-03 | BD-037, partial: `xtask lint wip` measures the rolling 7-day allocation share two or more phases ahead, with the BET-18 signal and the M0/M1 deadlock record; no allocation source is declared yet |
| FrankenSim leaf closures on both ISAs | Milestone (untagged) | 2026-12-03 | BD-028: aarch64 receipts for B, C and P from the dsr host `mmax`; C's closure passes, and B's and P's fail on the same upstream tests as on x86-64. Also §60.3 erratum E-WK0-01 for `forl-emissions` and G-WS-01's `GateRunRef` with its registered digest |
| Independent verification closes, and G-WS-01 passes | Milestone (untagged) | 2026-12-03 | FrankenSim pinned at C; BD-023, BD-025, BD-028, BD-040 (NotTriggered) and BD-024 closed on fresh-context verifiers' re-runs; three G-WS-01 defects they found fixed; G-WS-01 reads pass at WK0 for the first time |
| The ICR and forl-types close | Milestone (untagged) | 2026-12-03 | BD-004 closed on an independent re-hash of the intake (the ICR check's fail-open fixed first); BD-029 closed after its verifier's gaps were filled (typed `GradeTokenError`, non-exhaustive `IdError`, 93 golden codec vectors identical on both ISAs, decoder fuzz, an e2e script on both ISAs); BD-030 and BD-031 become ready |
| BD-030 closes; main's red tests turn green | Milestone (untagged) | 2026-12-03 | BD-030 closed on independent verification (range properties, `Tick` tombstone, pinned compile-fail codes, 29 golden stamps identical on both ISAs, a delta check at `9898121`); bd_032 covers `loc_budget`; refusal rows 116 and 941–944 make BD-031's live-tree test pass, leaving 157 raiser findings for six owner rulings |
| First public commit | Commit | 2026-11-29 | [`d9b2636`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d9b2636f20dd5d55b7abd3f12fab70e5593848a0): the full plan, task graph and planning history |
| X2 review commit | Commit | 2026-11-29 | [`5328cd3`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/5328cd39fbcabf1f06f1c37a7299b3403cc9344b): the X2 findings applied to 456 issues, 22 plan errata, 92 new edges |

---

## 1) Research and framing (2026-11-27)

The project started from a deep-research brief, then built a wide evidence base before any design was written. Six
research reports surveyed the sibling projects FORL reuses, the refining methods and the public data. An evidence-first
modes-of-reasoning analysis audited the architecture's load-bearing claims. A Brenner-style hypothesis session tested
competing framings.

### Delivered capability

- **Deep research:** the brief and its result (DRP, DR).
- **Research reports:**
  - R1: FrankenSim and the materials database;
  - R2: the FrankenMining digest, the worked example for depth and claim discipline;
  - R3: the fit with franken_accounting;
  - R4: the runtime suite and sibling projects;
  - R5: a US/Canada public-data catalog, as CSV and markdown;
  - R6: state-of-the-art refining methods.
- **Modes-of-reasoning analysis** (run `20261127-forl-arch`): an evidence case with E### ids, 137 independently
  audited claims (C001–C137) and a decision report. The plan cites these claims by id and audit status.
- **Idea pass:** 30 ideas, narrowed to the best 5, then expanded to 15.

### Closed workstreams

- [`deep_research_prompt.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/deep_research_prompt.md),
  [`deep-research-result-chatgpt.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/deep-research-result-chatgpt.md)
- [`planning/research/`](https://github.com/Dicklesworthstone/franken_oil_refining/tree/main/planning/research)
- [`MOR_CLAIMS.jsonl`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/MOR_CLAIMS.jsonl),
  [`MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md)

The Brenner session workspace (`planning/brenner/`) has its own nested git repository and is not in this repository.

## 2) Plan drafting and assembly (2026-11-27)

The plan was written as 15 part drafts, D1–D15, all against one spine, so that parallel drafters could not drift on
thesis, ADRs or fixed decisions. A generator renders §70–§72 (phase exits, gate index and bead tables) from bead lines,
and an assembler joins the parts. Checkers then verify the bead DAG and the gate producers.

### Delivered capability

- **The spine** (`PLAN_SPINE.md`): thesis, ADRs and fixed decisions (FE-*).
- **Part sources** `01_part0_partI.md` to `15_appendices.md`, assembled by `assemble.py` into
  `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md`.
- **The bead-table generator** `gen_partXI/gen.py`, which renders §70–§72 from `beads_{a,b,c}.txt` and the template.
- **Checkers:**
  - `check_beads.py`: unknown deps, cycles, later-phase dependencies;
  - `check_gates.py`: missing, late or ghost gate producers.
- **First validation:** 279 beads, 630 edges, 0 cycles and 0 missing acceptance tests. One deliberate cross-branch
  edge set makes the M2 exit wait on the M2′ beads.

### Closed workstreams

- [`planning/plan_parts/`](https://github.com/Dicklesworthstone/franken_oil_refining/tree/main/planning/plan_parts)
  (see `DRAFTER_BRIEF.md` and the "lead pass" and "validation" rows of `LEAD_INTEGRATION_LOG.md`)

## 3) Multi-model review rounds R1–R5 (2026-11-27 to 2026-11-28)

Five review rounds used Claude, Codex and Gemini reviewers, with scopes rotated between rounds. After each round, lead
integrators applied the accepted proposals and measured the change. The rounds stopped once reviewers no longer
proposed new crates, phases, gates or refusal codes.

### Delivered capability

| Round | Changed lines |
|---|---|
| R1 | ≈ 2,680 |
| R2 | 3,156 |
| R3 | 2,507 |
| R4 | 1,568 |
| R5 | 1,019 |

- **Changed-line counts:** in R5, only 506 of the 1,019 changed lines were prose; the rest was generated §72 text.
- **Structural additions in R1–R4:**
  - a confirmation lane and a fork engine for M1;
  - netback valuation;
  - an internal-movement journal;
  - capital scoring;
  - an entrant surface;
  - 13 new gates in R3;
  - the §0.8 register in R4.
- **R4 and R5 self-containment and justification audits:** the share of sampled beads judged READY rose from 17% to
  42%.

### Closed workstreams

- [`planning/reviews/`](https://github.com/Dicklesworthstone/franken_oil_refining/tree/main/planning/reviews):
  `REVIEW_BRIEF.md`, `R1_*` to `R5_*`, `SWEEP_BRIEF_R*`, `INTEGRATOR_BRIEF_*` and the dispositions.

## 4) External deep review (2026-11-28)

An external deep review of the R4-closed plan produced 93 findings, twelve expansion tracks (A01–A12), twelve numeric
fixtures and a preserve list. The lead recomputed every fixture number before integrating. This was a deliberate
foundational revision, not churn.

### Delivered capability

- **Spine rulings:**
  - ADR-026: species balance via Δn = Nξ;
  - ADR-029: expansion tracks A01–A12, with four new crates (`forl-lab`, `forl-compile`, `forl-voi`, `forl-synth`)
    and gates G-XT-01..12, none blocking an existing phase exit;
  - FE-34: the owner-value objective.
- **The plan grew** from 20,982 to 25,869 lines. Beads went from 351 to 377, edges from 1,082 to 1,206, and gates
  from 228 to 240.
- **Confirmation review:** a second-model confirmation pass (`EDR_CONFIRM_agy.md`) and a residual fix closed the round.
  Every EDR proposal was agreed or partly agreed; none was rejected.

### Closed workstreams

- [`planning/reviews/DR_GPT_DEEP_REVIEW.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/planning/reviews/DR_GPT_DEEP_REVIEW.md)
  and `EDR_A_DISPOSITION.md` to `EDR_F_DISPOSITION.md`

## 5) Conversion to beads (2026-11-28)

The §72 bead tables were converted into a `br` workspace (prefix `forl`). Every bead was then elaborated into a
self-contained work order, so that an implementer never needs the plan.

### Delivered capability

- **Stage 1:** the program epic, 10 phase epics and 52 work-package epics, with the 377 plan beads as children. All
  plan edges became blocking edges. Conditional beads are held with `conditional:<trigger>` labels.
- **Stage 2:** each bead got 16 required sections:
  - purpose;
  - background;
  - scope;
  - design and contracts;
  - inputs and outputs;
  - acceptance criteria;
  - gates, statistics and kills;
  - unit and property tests;
  - end-to-end scripts;
  - logging and evidence;
  - failure modes and refusals;
  - open questions;
  - definition of done;
  - provenance.

  Large beads were split into ordered children. Churn was 87.97%.
- **Validator** `check_br.py`, with checks G1–G7 and D1–D5:
  - G1–G7 are graph checks: one issue per plan bead, no lost plan edge, parentage, no cycles, held conditionals,
    labels, and last-child edges for split epics;
  - D1–D5 are description checks: required sections, no stage-1 cards, named gates and kills, a test plan, and a
    length floor.

### Closed workstreams

- [`planning/beads_conversion/`](https://github.com/Dicklesworthstone/franken_oil_refining/tree/main/planning/beads_conversion):
  `import_to_br.py`, `export_beads.py`, `BRIEF_STAGE2_ELABORATE.md` and `logs/stage2_*`.

## 6) Bead polishing and rulings P1–P3R (2026-11-28 to 2026-11-29)

The polishing rounds alternated two kinds of pass. Polish passes revised beads in slices and logged questions, plan
errors and cross-slice requests. Ruling passes resolved those items under eight ordered ruling principles: for
example, the spine and canonical homes win, refusal subcases go under existing codes, and [U] thresholds fail closed.
Confirmed plan errors went back into the plan sources as errata, so the plan and the beads stayed in agreement.

### Delivered capability

| Round | Work | Churn |
|---|---|---|
| P1 | Polish plus rulings S1–S5; about 310 errata applied; §60.9 gained 46 merged subcase keys and no new codes | ~2% |
| P2 | 15 thematic slices over 605 beads | 15.69% |
| P2R | Rulings; 110 errata applied (89 as written, 21 adapted) | 1.81% |
| P3 | 16 crate slices; 102 cross-slice requests, all applied; 626 issues | 7.75% |
| P3R | About 224 rulings and about 95 errata; 633 issues | 1.88% |

- **Lead decisions P3-L1 to P3-L5:**
  - phase-epic priority equals the highest work-package priority;
  - one test-dependency policy;
  - epic counts are refreshed by the lead;
  - the `QuarantineCapture` grantee;
  - `forl-clock` owns `EventQueue`.
- **A planned P4 round was stopped early** because its token cost was out of proportion to falling churn. Later
  review went to other model families instead.

### Closed workstreams

- `planning/beads_conversion/logs/`: `P1_*`, `P2_*`, `P2R_*`, `P3_*`, `P3R_*` and `P1_lead_decisions.md`
- The P1, P2R and P3R rows of `LEAD_INTEGRATION_LOG.md`

## 7) Cross-model review X1 (2026-11-29)

Claude's own polishing had flattened out, so two other model families reviewed the most consequential beads read-only:
the full critical chain and every phase exit, WK0 to M6. Codex took WK0–M1 and Gemini 4 Neon took M2–M6. Each finding
was independently verified before it was applied, and statistical claims were recomputed with scipy.

### Delivered capability

- **84 findings:** 70 confirmed, 14 partly confirmed, 0 rejected. 82 beads changed and 9 blocking edges were added.
- **Notable fixes:**
  - the hourly-fork throughput threshold is 34,560/73 ≈ 473.42, so a rate must reach at least 474, and the claim now
    also needs a latency receipt;
  - the §14.13 realizability certificate is now bound-aware (a Farkas pair over sub-account bounds) and carries an
    integrality witness;
  - two accounting property tests asserted false invariants and were replaced;
  - test placements that broke the dev-dependency policy were moved;
  - stale exit inventories were corrected.
- **Nine plan errata** were applied, with lead decisions X1-L1 (`forl-gym-contract` → `forl-rulebook` for
  `LimitSpec`) and X1-L2 (`forl-capital` → `opt` and `runtime`). No refusal code was minted.
- **Graph at the end of X1:**
  - the plan has 26,298 lines, 377 beads and 1,265 edges;
  - `br` holds 633 issues and 2,568 blocking edges, with 0 errors, 0 cycles and 570 of 570 descriptions passing;
  - 19 beads are ready.

### Closed workstreams

- `planning/beads_conversion/logs/X1_codex.md`, `X1_gemini.md`, `X1_applied_*.md` and `X1_errata_*.md`

---

## 8) Cross-model review X2 (2026-11-29)

X1 covered only the critical chain and the phase exits. X2 took the cross-model review to the other 524 beads and the
epics. Gemini's quota ran out early, so Codex reviewed both halves read-only, filing each finding with its plan quote
and a proposed fix. One Claude Sonnet verifier at a time then checked and applied the findings in 13 batches of about
50, bead by bead, with one write per bead.

### Delivered capability

- **660 findings:** 639 confirmed, 20 partly confirmed, 1 sent to the lead, 0 rejected. 456 issues changed (2.90% of
  description lines) and 92 blocking edges were added, none removed. Every new edge respects phase order and closes no
  cycle.
- **Independent checks by lead scripts after every batch:**
  - a no-loss scan (`x2_lossscan.py`) over all 456 changed beads found 0 lost lines;
  - a quote audit (`x2_quotecheck.py`, `x2_quotefuzzy.py`) of all 719 quoted plan passages found none unsupported;
  - every number written into a bead was recomputed, with scipy for the statistical ones;
  - an echo search fixed stale copies of each replaced term in sibling beads.
- **Notable fixes:**
  - beads and §16 named a `HostScope::CrossHost` variant that does not exist; they now read `OneHost` until a measured
    cross-ISA comparison supports `CrossIsa`;
  - a class that is installed but missing at run time reads Pending, not NotApplicable (§66.1);
  - repetition-rate gates such as FX-EDR-16 now draw disjoint frozen seed sets per repetition, so their ≥ 95% and
    ≥ 99% pass fractions are real probabilities;
  - a valid cross-version token handle used for an out-of-scope action must refuse 304 `no_grant` (BD-201, BD-226,
    BD-253.2);
  - test placements that would have closed dependency cycles (`forl-contract` ↔ `forl-baselines`, `forl-workforce` ↔
    `forl-world`, `forl-unitops` ↔ `forl-flowsheet`) moved to higher crates with every case kept;
  - stale epic inventories were rebuilt from the live graph; the M1 exit's Pass row was missing BD-163.
- **22 plan errata** (16 applied, 5 adapted, 1 already applied by X1) and **lead decisions X2-L1 to X2-L3**:
  BD-065.1 captures the FRS snapshot itself; BD-067 ingests the CA-20 tuples (new edge BD-073.1 → BD-067); BD-159.3's
  full `vv-m1` drill reads Pending until BD-326 and BD-183 exist, and BD-326 cannot pass without it.
- **Graph at the end of X2:**
  - the plan has 26,326 lines, 377 beads and 1,265 edges;
  - `br` holds 633 issues and 2,660 blocking edges, with 0 errors, 0 cycles and 570 of 570 descriptions passing;
  - 19 beads are ready.

### Closed workstreams

- `planning/beads_conversion/logs/X2_codex.md`, `X2_applied.md`, `X2_errata.md`, `X2_errata_applied.md` and
  `X2_lead.md`; the verifier brief `planning/beads_conversion/BRIEF_X2_APPLY.md`

---

## 9) WK0 archive captures: EP 724, CSB, CEC Fuels Watch, GHGRP and the 2011 Refinery ICR (2026-11-30)

The first implementation work. Two WK0 corpora can disappear at any time, and the plan says to capture them on day one
without waiting on any decision (§49.7):

- the STB EP 724 consolidated workbook, discontinued after 2026-12-31;
- the CSB investigation record, whose FY2027 elimination is proposed.

Both were captured into a content-addressed intake at `/Users/Shared/forl-archive/intake`. That is operator-owned
storage outside `$BIG_SCRATCH` and `$BUILD_SSD`. Only locators were committed: URL, UTC and BLAKE3.

### Delivered capability

- **WK0 archive tooling** in `scripts/archive/`, Python stdlib plus `b3sum`:
  - `forl_archive.py`: capture, the "archive manifest evidence check" and the owner escalation record;
  - `csb_crawl.py`: the CSB crawler with a frozen investigation denominator;
  - `wayback_mirror.py`: labelled Internet Archive mirror copies of publisher-gone objects, never substituted and
    never counted.
  - The tools refuse an undeclared job budget (919) and a scratch or temporary intake. There are 19 test cases
    against real local HTTP servers (13 for BD-003, 6 for BD-009); they never delete or overwrite a file.
- **WK0-10, STB EP 724 (BD-003): `Partial`.**
  - 6,516 of 6,536 files captured (1.43 GB), including the consolidated "All Class I" workbook through 2026-11-18.
  - 20 files are HTTP 404 at STB itself; a second client confirmed each one. Internet Archive copies are kept for
    all 20, but 13 of them are empty.
  - The owner escalation record was written early.
- **WK0-06, CSB (BD-009): `Partial`.**
  - 134 investigations frozen and all 134 pages captured, with 1,032 documents (1,377 files, 1.15 GB).
  - 6 objects are unreachable at CSB: one recommendations table returns HTTP 500, and its own URLScan filter rejects
    5 PDFs with `&` or `’` in their names. Mirror copies are kept for 2.
- **WK0-08, CEC Weekly Fuels Watch (BD-011): `Captured`, the first WK0 row to pass arm 00a.**
  - The current workbook keeps the north/south Region split from 2005-01-07 through 2026-02-06; every week since is
    statewide only.
  - Two earlier dated paths CEC still serves are kept as candidate originals. Both pass the same Region check.
  - The row records the citation dates CEC asks for: last upload 2026-11-25 and retrieval 2026-11-30.
  - `ST-01` has unknown terms, so the bytes sit in a separate 0700 quarantine store, captured for {Fetch, Retain}
    only.
  - CEC's Conditions of Use forbid commercial use. That clause is now part of the OPEN-DATA-02 counsel question.
  - Tooling: `scripts/archive/cec_capture.py`, with 14 more test cases; the evidence check gained an explicit-index
    branch.
- **WK0-02, GHGRP Subparts Y, C, P and MM, RY2010–RY2023, plus the EIP FOIA RY2024 set (BD-005): `Captured`.**
  - All 59 parts are `Captured`: 568 files, 394 MB, nothing missing.
    - 56 are (RY, subpart) parts, each with one Envirofacts CSV extract per table. The table list comes from the
      Envirofacts metadata service and is archived.
    - The other three are the multi-year Subpart C zip, the EPA-14 files, and the FOIA set.
  - Envirofacts gives no row counts, so every extract's count is proved by paging. All 560 extracts reconciled on
    the first fetch.
  - The plan did not know where the FOIA set was. EIP publishes it as a public Drive folder holding the RY2024
    workbook and EPA's close-out letter for request `2025-EPA-07958`. Its bytes sit in the quarantine store only.
  - EPA's Disclaimers page limits documents to non-commercial use, which is narrower than RR5's "public domain" note.
    This is recorded for BD-035 and counsel.
  - Tooling: `scripts/archive/ghgrp_capture.py`, with 10 more test cases. The evidence check gained per-part stores,
    part terms re-hashing and refusal of a duplicate snapshot row.
- **WK0-01, the 2011 Petroleum Refinery ICR, Components 1–4 (BD-004): `Partial`, with every Access table verified.**
  - The 16 EPA objects are captured (1.09 GB):
    - the Component 1 database (59.5 MB, 209 tables);
    - the Components 2–4 database and its zip (the zip's member is byte-identical to the database);
    - the modeling-file database, the HEM inputs zip and the KMZ zip;
    - five test-report pages and their reports.
  - Part EPA-21 is `Captured`. Part EPA-22 is `Partial`: 11 regulations.gov docket documents await API quota, since
    `DEMO_KEY` allows 10 calls a day.
  - The row and the raw capture receipt are written before any extractor runs. An e2e crash path, with extractor B
    stopped by its budget guard, leaves both byte-identical.
  - All 211 tables (833,626 rows) were extracted by two independent readers, mdb-reader 3.2.1 (JavaScript) and
    Jackcess 5.0.4 (Java). They agree cell for cell on every table, so all 211 canonical CSVs are qualified and
    appended under their parts.
  - mdbtools, which RR5 names, is kept as a recorded cross-check only. It differs on 35 tables: it rounds doubles to
    16 digits, breaks pre-1900 dates, and reads a zero-length string as NULL. access-parser cannot read the file.
  - Tooling:
    - `scripts/archive/icr_capture.py`, with `capture`, `extract`, `check` and `compare`;
    - the two extractor runners, with the extractor A npm lock committed;
    - a Jackcess fixture generator;
    - `tests/fixtures/bd_004/`;
    - 17 more test cases, which drive both real extractors on real `.accdb` files.
- **An owner decision calendar** at the top of `planning/beads_conversion/OWNER_QUESTIONS.md`. It sorts the open owner
  items into those to decide now, those that must wait for evidence, and those that are cheap to decide later.

### Closed workstreams

- BD-011 (CEC Fuels Watch) and BD-005 (GHGRP) closed on their acceptance; evidence in `evidence/BD-011/` and
  `evidence/BD-005/`.
- BD-003 and BD-009 stay open until the owner rules on publisher-gone files, and BD-003 also waits on its
  December sweep. BD-004 stays open until its 11 docket documents are captured. Evidence: `evidence/BD-003/`, `evidence/BD-009/` and `evidence/BD-004/`, each with a `NOTES.md`.

---

## 10) WK0 archive captures, second wave: TRI, the Canada and assay corpora, CESER SitReps, EIA Atlas mirrors, and substitution checks (2026-11-30)

The second wave of §49.7 captures. It also hardened the shared tooling, after a publisher was found answering data
URLs with an HTML page. Every corpus row's evidence is in `NOTES.md` in the bead's folder under `evidence/`.

### Delivered capability

- **WK0-03, TRI Basic Data and Basic Plus files, RY1987–RY2024 (BD-006): `Captured`.**
  - 88 files, 4.77 GB:
    - 38 national Basic Data files (122 columns every year);
    - 38 national Basic Plus zips;
    - the Basic Data documentation and the Basic Plus guides page with its ten file-type PDFs.
  - The year list and the download template are parsed from the archived page. A probe for RY2025 answers 404, so the
    panel ends at RY2024.
  - The refinery subset (`30. PRIMARY NAICS` = 324110) is a query object, not a filter: the archived files stay
    national. Its per-year yields (136,313 rows in all) carry subset digests that the check reproduces from the
    archived bytes.
  - TRIFD values are kept as served. From RY2003 on, a growing number are 15 characters with four leading digits,
    not five (17,577 in RY2024).
  - Tooling: `scripts/archive/tri_capture.py`, with 16 test cases. They include a pre-filtered file, coerced
    facility ids and a short count.
- **WK0-09, four terminated or frozen sources in one row (BD-012): `Partial`.** One part per source:
  - ASY-12, the DOE SPR assays: `Captured`, in the quarantine store, since its terms are unverified. That is the page,
    its 16 Excel files, the Crude Oil Assay Manual and three SDS PDFs. The older-year directories were probed and
    logged; none lists files.
  - CA-26, the ECCC Crude Oil and Petroleum Product Database: `Captured`. That is the CKAN record, its 11 resources,
    the publisher's directory listing and two files only that listing holds. Every size agrees with the listing.
  - ASY-15, COA: `Captured`. Both zip routes served identical bytes, which makes one content-addressed file with two
    source URLs.
  - CA-03, StatCan: `Partial`. It has all six full-table CSV zips and the WDS cube metadata, with status flags kept
    as returned: `CURRENT` on series that ended in 2016 or 2018.
    - The table viewer page sits behind a Cloudflare security check (403). Its mirror snapshot is recorded, not
      substituted.
  - FE-23 licence rows are written at capture, provisional until the ids reach `registries/sources.toml`:
    - ASY-12: `TierA` with `TermsUnverified`;
    - ASY-15: `TierBAttribution` with its CC BY notice;
    - CA-26 and CA-03: `TierA` with attribution.
  - Tooling: `scripts/archive/ca_assay_capture.py`, with 16 test cases. They cover the X2 #13 all-four-gone row, the
    COA route rules, the SPR count rule and each licence-row class error.
- **WK0-07, DOE CESER hurricane situation reports (BD-010): `Captured`.**
  - 248 files, 84.9 MB: 222 SitReps across 15 events, with the index, the event pages and the terms page.
  - `published` is the printed issue time only: 208 clock times and 14 date-only one-day intervals, none taken from
    the retrieval time.
  - HC-02 (Katrina and Rita, 2005) is flagged because the current index links no 2005 SitRep, and the NETL archived
    routes no longer resolve. Their 42 SitReps come from the recorded Internet Archive snapshots as labelled raw
    copies; that is the bead's archived-route rule, not a substitution.
  - Every dead URL now logs `SOURCE_GONE` with the mirror tried. A live replay, kept in
    `evidence/BD-010/supplementary/`, shows this with byte-identical objects.
  - Tooling: `scripts/archive/ceser_capture.py`, with 13 test cases.
    - It records redirect chains hop by hop and retries the DOE alias hosts on `www.energy.gov`.
    - It paces Internet Archive fetches; two earlier runs came out `Partial` on refused connections and are kept in
      `superseded/`.
- **EIA-25 Energy Atlas mirrors, a child of WK0-05 (BD-008.2): `Partial`, handed to BD-008.**
  - The withdrawn FeatureServer/22 still answers `499 Token Required`. The answer is stored.
  - A search plan was digested before the first query: 11 queries, a UTC cutoff and the eligibility predicate's
    digest. The 252 ArcGIS Online candidates were each judged on the cutoff and four criteria, with the reason on
    every row: family, inspectable terms, EIA lineage with an as-of date, and schema, units and national extent.
  - 18 mirrors were frozen, every feature reconciled by object id:
    - refineries: 7 copies across the 2019, 2020, 2021 and 2023 editions;
    - petroleum product terminals: 3 copies, editions 2020-01, 2023-06 and 2024-06;
    - crude oil pipelines: 8 copies of the January 2020 edition.
  - No petroleum product pipeline copy states an as-of date with inspectable terms. That kind is a `SOURCE_GONE`
    receipt naming all 30 attempted mirrors.
  - Tooling: `scripts/archive/eia_atlas_capture.py`, with 17 test cases. The named check, "mirror eligibility
    evidence check", recomputes every eligibility row from the archived bytes.
  - An item owner is an ArcGIS username, often a personal e-mail address. Evidence keeps only its BLAKE3 digest and
    the archived file holding it. The first run had written usernames into its evidence, so that evidence was moved
    to the operator's private store before any commit, and the capture was rerun.
- **Substitution is now refused everywhere.**
  - The package's ECCC URLs now answer every file with the catalogue app's HTML shell: status 200, 2,200 bytes. The
    first BD-012 run stored that shell as the CSV, XLSX and PDFs. Its row was never merged, and its evidence is kept
    in `evidence/BD-012/superseded/`.
  - Every capturer's base check (`forl_archive.py check`) now verifies each archived object's signature against its
    name. It re-verified the five earlier rows (8,693 files) and found no substituted page.
  - The BD-012 capturer resolves a mismatched file through the publisher's own catalogue API, recording both URLs.
- **Signed URLs never reach the evidence.** `forl_archive.fetch` and the CESER hop log replace a signed-storage query
  (Azure SAS `sig=`, S3 or GCS signatures) with `?<signed-query-redacted>`. Eleven BD-012 log lines were redacted
  before commit.
- **Parallel captures without a registry race.** Each e2e script takes `FORL_REGISTRY`, a side registry. A new
  `forl_archive.py merge` moves its rows into the main registry: it refuses to rewrite a `Captured` row, supersedes a
  `Partial` one, and parses every merged row back.
- **Honest fixtures.**
  - The BD-003 site's `a.xlsx` placeholder is served inside a real zip, and a new `honest_typed/` set is the passing
    fixture.
  - The 2026-11-29 `honest/` set is kept, and it now fails on exactly that placeholder.
  - The BD-004 and BD-005 in-test zips are real zips.

### Closed workstreams

- BD-006 (TRI) closed on its acceptance. Check "archive manifest evidence check": exit 0; output
  `blake3:9b151aaf…e0b7`.
- BD-012 stays open: its one gap needs a fetch that passes StatCan's bot check, which the capturer never attempts.
  Check output `blake3:f396b2c1…0dc3`.
- BD-010 (CESER) closed on its acceptance: check output `blake3:be59ba60…2819`.
- BD-008.2 (EIA Atlas mirrors) closed. Its handoff, `evidence/BD-008.2/handoff.json`, waits for BD-008, which
  also needs BD-008.1. Check output `blake3:f7d3c906…392c`.

---

## 11) WK0 forecast-ledger skeleton (BD-014, 2026-11-30)

The public forecast ledger needs every registration hashed, chained and RFC 3161 time-stamped by two independent
authorities before the release it predicts (IW-18, §52.4). BD-014 builds that machinery and declares the WK0 ledger's
format. BD-015 makes the registrations.

**Delivered capability**

- `forecasts/wk0/format.json`, declared before any registration:
  - canonical sorted-key JSON with decimals as strings;
  - `id = BLAKE3("forl.forecast.commitment.v1" ‖ body)`, and a genesis;
  - the SHA-256 imprint algorithm, with changes recorded;
  - the two TSAs and their archived anchors;
  - the pinned `openssl ts -verify` and the counting rule.
- OPEN-RET-04 default (DESIGN): DigiCert and FreeTSA, the pair that the mining project used for its forecasts of fiscal 2026. They have different
  operators and different roots, and the DigiCert anchor is byte-identical to the macOS system root.
- `scripts/forecast/forl_forecast.py` has `init`, `register`, `timestamp`, `verify`, `index`, `admit`, `check` (the
  `forecast skeleton receipt verifier`) and `report`. Its rules:
  - Bodies, tokens and envelopes are write-once.
  - A commit hash counts only when `origin/main` holds the body and its tokens byte for byte; the commit time is never
    read.
  - The admission envelope, outside the signed body, carries `timestamp_policy`, the proven commit time, the frozen
    `lead` and `counted`.
- `scripts/forecast/tsp_verify.py` is an independent RFC 3161 verifier. It is a stdlib DER and CMS parser with RSA
  PKCS #1 v1.5 and ECDSA P-256/384/521, ESS signing-cert checks, a critical timeStamping EKU and a path to the anchor
  valid at genTime. It fails closed. A receipt counts only when it and the pinned OpenSSL both verify.
- The live e2e run, `scripts/e2e/bd_014_ledger_skeleton.sh`, exited 0:
  - sample 1 is `TwoIndependentTsa`, counted, `Forecast`;
  - sample 2, with one token withheld, is `SingleTsaPlusGit` and not counted;
  - a copy with one flipped byte fails with both verifiers;
  - the check is clean (`blake3:d7211ebb…c387`).
- Tests: `scripts/forecast/test_bd_014.py`, 27 cases. 23 run against real local OpenSSL TSAs and a real git origin,
  and 4 use the archived DigiCert and FreeTSA tokens and their planted variants.

**Findings**

- OpenSSL 4.1.0 `ts -verify` ignores the SignerInfo signature-algorithm OID. It accepts a real token whose OID was
  replaced by one that names no signature algorithm, for both RSA and EC. The independent verifier refuses it, so
  the receipt never counts and the check reports the disagreement. BD-049's Rust verifier should keep this strictness.
- OpenSSL's warning text put an absolute local path into the two sample envelopes. The first was pushed by the e2e's
  own commit. The oracle now runs with relative paths, and a test keeps local paths out of every ledger file.
  Removing the string from history needs the owner's approval.

---

## 12) Owner-ruling registry and packet (BD-001, 2026-11-30)

Every OPEN item routed to the owner carries a fail-closed default that governs until an ADR records a ruling (§69.1).
BD-001 gives those defaults one home, with digests and an in-force status, and sends the owner the packet. It is
the first bead on the plan's longest chain: BD-021's Commit 1 needs its delivery receipt.

**Delivered capability**

- `registries/owner_rulings.toml` has 27 rows:
  - the 21 OPEN-OWN rulings;
  - the owner-routed OPEN-DATA-03 (alias OPEN-DEL-02), OPEN-DEL-01, OPEN-DEL-03 and OPEN-SEC-01;
  - the lead-ratified OPEN-R1-04;
  - OPEN-SEC-02 as an evidence-linked `Superseded` record.

  Text is verbatim from §69.2, §69.4, §70.16, §63.9 and Part VII. Wording the plan does not give is labelled "lead
  wording". Each default carries a BLAKE3 digest and is in force until an ADR, each row carries a row digest, and
  the six durable-output blockers (OPEN-OWN-02, -04, -15, -17, -18, -19) are flagged.
- [`docs/owner/packet.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/docs/owner/packet.md)
  is generated from the registry and regenerates byte for byte. It opens with the ruling queue, OPEN-DATA-03 first
  (by 2026-12-15), and every default shows its digest. `docs/owner/rulings_rendering.md` is the WK0 blocker rendering
  that BD-280 reads.
- `scripts/owner/owner_rulings.py` is the standalone `owner-rulings Day-1 checker`, the renderer and the delivery
  receipt. It checks the schema, the §60.9 id grammar, the R1 aliases read live from §69.2, the blockers, both digests,
  ADR files, evidence links and OPEN-R1-04's lead role.
- The delivery receipt (`evidence/BD-001/delivery.jsonl`) records the delivery lead delivering to the owner at
  09:06 UTC, through commit `d0ab11c` on the public repository. It binds the 26 defaults in force by digest.
- Tests: `scripts/owner/test_bd_001.py`, 37 cases. `scripts/e2e/bd_001_owner_packet.sh` passes steps 1–5, and its
  liveness record shows the planted defect rejected and the honest control accepted.

**Closed workstreams**

- BD-001 closed: e2e output `blake3:a4e9d47f…6678`, delivery receipt `blake3:23703165…13f0`.

## 13) The 2023 NEI point-source archive (BD-007, 2026-11-30)

The 2023 National Emissions Inventory (SRC:EPA-17) is the facility-process emissions corpus the refinery-level
models calibrate against. Snapshot WK0-04 archives the point files and their documentation together.

**Delivered capability**

- Row `WK0-04` (`Partial`) in `registries/archive_snapshots.toml`:
  - 276 content-addressed objects, 483,781,986 bytes, manifest `blake3:ef065423…c304`;
  - the facility-process by-region zip (11 members) and the SMOKE FF10 point flat file, with their zip CRCs verified;
  - the supporting-data page, the EPA terms snapshot and the TSD book on gaftp.
- Three runs archived identical bytes, with 0 mismatches when every object was re-hashed. The third run's capturer
  adds a `SOURCE_GONE` record plus the Wayback mirror it tried for each dead object. The four TSD objects that EPA
  serves as 404 have no Wayback copy, and nothing was substituted.
- The row was captured into a side registry beside the parallel captures and merged with `forl_archive.py merge`.
  The named check, "archive manifest evidence check", gives byte-identical output on both registries
  (`blake3:6c42d8fb…0795`).
- Details: [`evidence/BD-007/NOTES.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/evidence/BD-007/NOTES.md).

**Closed workstreams**

- None. BD-007 stays open until the owner's gap ruling or a replay after EPA restores the objects.

## 14) Commit 1: the Rust workspace skeleton (BD-021, 2026-11-30)

Commit 1 is the first code on the plan's critical chain. It follows BD-001's packet delivery (P-02). It holds the
workspace that every later crate joins, the lints that hold from the first line, and the receipt that proves a build.

**Delivered capability**

- The Cargo workspace:
  - six members: `forl-types`, `forl-registry`, `forl-runtime`, `forl-store`, `forl-src` and `xtask`;
  - edition 2024, resolver 3;
  - every crate has `#![forbid(unsafe_code)]` and a `CONTRACT.md` with charter, API, invariants and budget from
    §60.3.
- One asupersync, `=0.7.0` with `default-features = false`, named only by `forl-runtime` (L-4, INV-RT-01). The
  `sqlite` feature is banned (L-5).
- `rust-toolchain.toml` pins `nightly-2026-08-31`, provisional until G-SUB-RESOLVE (BD-281).
- `CARGO_TARGET_DIR` is derived from `$BUILD_SSD`. The derivation refuses when the variable is unset, empty,
  relative, missing, not a directory or read-only. The library, the binary and `scripts/env/forl_cargo_env.sh` agree.
- `xtask` subcommands:
  - `lint unsafe`: a hand-written lexer over every crate root and file, covering `allow`/`expect`/`warn`, `cfg_attr`,
    `deny`, the `unsafe` keyword, and unparseable or unreadable files;
  - `check one-asupersync`;
  - `target-dir`;
  - `digest` and `source-digest`;
  - `scan volume-paths`;
  - `receipt write` and `receipt validate`, for the `forl.receipt.v1` record with the §62.6 field set and recomputed
    digests.
- `scripts/e2e/bd_021_week1_receipt.sh` builds, lints and tests with `--locked`, then writes one receipt per host.
- On x86-64 Linux (rch worker): `fmt` clean, `clippy -D warnings` clean, 27 tests passing.
- The x86-64 week-1 receipt passes and validates, at commit
  [`ff38fba`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/ff38fbadc3b9cafb2f8afefc7694dac38e96f869): source digest `b04c8c9b…9ffb`, receipt
  `blake3:f84dbd7e…5716`. The first attempt failed honestly at step 6. Without `.git`, the volume-path scan read a
  test file that an earlier run had left in rch's target pool inside the worker checkout. `ff38fba` makes the
  no-git walk skip rch work directories, tagged cache directories and gitignored directories. Details:
  [`evidence/BD-021/NOTES.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/evidence/BD-021/NOTES.md).

**Closed workstreams**

- None yet. BD-021 closes with a week-1 receipt per declared native host. The x86-64 receipt is done; the aarch64
  receipt was then waiting on worker disk. Its current state is under Unreleased.

## 15) Registry-lock ADR drafts and premise attribution (BD-020, 2026-11-30)

No durable schema freezes before the registry lock's rulings (ADR-017, §62.1). BD-020 writes the drafts those
rulings will be made on, and keeps unratified premises marked as the lead's until the owner rules OPEN-OWN-15.

**Delivered capability**

- Seven drafts in [`docs/adr/drafts/`](https://github.com/Dicklesworthstone/franken_oil_refining/tree/main/docs/adr/drafts):
  - prefix;
  - the refusal registry;
  - the time types and the §25.1 `TimeTriad`;
  - `ComponentRef`;
  - `StreamState`;
  - `WorldIndex` on `DesignId`;
  - foil ids.

  Each draft is unnumbered and unfrozen, and names one ratifier route and the beads it unblocks.
  `scripts/owner/build_lock_drafts.py` builds them verbatim from the assembled plan. A test rebuilds them byte for
  byte, so a draft cannot drift from the plan.
- `registries/premise_attribution.toml` holds the seven NONGOAL rows, ADR-022 and the §49 data-lane schema. Every
  record is `lead_default` while OPEN-OWN-15 is `Default`, and each carries a policy that never reads attribution.
- `scripts/owner/lock_drafts.py` is the named "registry-lock draft and attribution check" (exit 0, 3, 5 or 8). It reads
  OPEN-OWN-15 from BD-001's registry. A `Ruled` row must carry the ADR's BLAKE3, and `owner` attribution is valid only
  inside the ADR's `Confirms:` scope (record ids or premise keys).
- Tests: `scripts/owner/test_bd_020.py`, 29 cases. `scripts/e2e/bd_020_lock_drafts.sh` passes steps 1–5. The `gate`
  liveness record shows the planted NONGOAL-03 owner attribution rejected and its twin accepted.
- Details: [`evidence/BD-020/NOTES.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/evidence/BD-020/NOTES.md).

**Closed workstreams**

- BD-020 closed: the drafts are in commit [`f861797`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/f861797f268bb7a8aaca8ad2a8b38c0a7082f5e1), and the
  delivery receipt is `blake3:8df416ab…f527` (`evidence/BD-020/delivery.jsonl`).

---

## 16) The first public forecast registrations (BD-015, 2026-11-30)

The forecast ledger is worth something only for weeks recorded before their outcomes exist: "a week not recorded
cannot be bought back" (§10.1). BD-015 puts the first real weeks into the BD-014 ledger, ahead of the WPSR week ending
2026-12-11 and the CER week ending 2026-12-15. They give M1's first calibration report resolved outcomes, and give
G-M0-FORECAST (BD-050) its first counted entries.

**Delivered capability**

- **The KILL-RET-LEDGER pre-registration** (`forecasts/wk0/preregistration/`) comes before any forecast. It lists
  families F1–F6, the `Forecast` and `Nowcast` lead classes, and one primary baseline per family and lead class from
  §10.3. DigiCert and FreeTSA stamp it, and both verifiers agree. `register` refuses with 510 until the
  pre-registration's latest possible issuance has passed.
- **14 frozen questions** (`forecasts/wk0/questions.json`):
  - F1: PADD 1–5 utilization;
  - F2: PADD 2 and 3 crude, gasoline and distillate stocks;
  - F3: CER utilization in its three regions.

  Each question has a pinned cutoff. F1 and F2 use EIA's published WPSR schedule; F3 uses a declared cutoff, because
  CER publishes no schedule. Each also names its vintage rule and lead window.
- **39 registrations:**
  - 25 companion baselines, persistence and seasonal-naive;
  - 14 entrant forecasts from `forl-wk0-seasonal-rw:v1`.

  Each has 19 quantiles under one CRPS contract and is computed only from archived inputs. The bytes are kept outside
  git, with locators in `inputs.jsonl`. A test proves that later weeks never change a model.
- **Results:** all 39 are indexed to [`3e0dc35`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3e0dc3584017a23aafe7bc33a01cbc917eab20b7)
  and admitted as `TwoIndependentTsa`. The count gives 14 counted `Forecast`-class public entries: F1 5, F2 6, F3 3.
  The baselines are excluded by role. The ledger check verifies the chain and all 78 tokens with 0 problems.
- **`scripts/forecast/wk0_registrations.py`** has subcommands `eligibility`, `fetch`, `terms`, `prereg`,
  `verify-prereg`, `build`, `register`, `count`, `evidence` and `first-availability`. Eligibility follows §52.4 and
  §49.8 and refuses with the registry's codes:
  - 510 for a late, at-cutoff or observed-update cutoff;
  - 213 for a missing baseline or contract;
  - 508 for an `Analyze` with no basis;
  - 513 for an Internal family or site marked Public;
  - 514 for changed resolver terms;
  - 902 for an S-NPP or Terra source in F5.

  F8 stays Pending until BD-375 records an ST-25 basis.
- **Tests:** `scripts/forecast/test_bd_015.py`, 30 cases. They include 31 planted questions
  (`tests/fixtures/bd_015/`) and ledger cases on BD-014's local TSAs:
  - a nowcast, a single receipt and same-root TSAs: each not counted;
  - an Internal family;
  - a missing or uncounted baseline;
  - an early CER release: the earlier instant binds;
  - an edit as a new id;
  - a chain deletion: 505.

  `scripts/e2e/bd_015_first_registrations.sh` passes all five steps and prints the counted table.
- **Details:**
  [`evidence/BD-015/NOTES.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/evidence/BD-015/NOTES.md).

**Closed workstreams**

- BD-015 closed. The F9 entries C125 and C126 are split to BD-015.1, which waits on a resolver decision and blocks
  BD-280.

---

## 17) Delivery documents: the watch list, the human budget, the counsel and pilot packets (2026-11-30)

Four WK0 beads produce documents that people act on. Each is generated from a registry or checked by a script with
planted cases, so a later edit cannot quietly drift from its source. Commit:
[`2ee8d08`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/2ee8d08b7197b2305c8f77b0de1440f21acd05ec).

**Delivered capability**

- **BD-019, the "already answered" watch list** (`docs/delivery/watch_list.md`). It holds five watch items, the App.
  K.5 fire condition and the per-milestone re-check procedure. `scripts/delivery/watch_list.py check` verifies it, and
  `verify-pages` recomputes the nine stored page digests. The WK0 readout does not fire for any item. That is absence
  after one bounded search per item, not proof. One page (BCG) returned 403 and is marked `stale`. 20 tests.
- **BD-018, the human-throughput budget** (`registries/human_budget.toml`, `scripts/budget/human_budget.py`). The
  approver line is 120 / 6 / 20, so N_max = 20. The salt calendar matches §45.4: 150, 300 and 750 approver-days. The
  G-SG-01 gym and surface arms fit a 20 h/week reviewer quota. The reviewer, ceremony and sponsor hours are `[U]`
  placeholders with `owner_confirmed = false` until the budget owner declares them. 25 tests.
- **BD-342, the OPEN-DATA-02 counsel packet** (`docs/counsel/open_data_02.md`, from
  `registries/open_data_02_rows.toml`). 45 rows, `SRC:ST-01` to `ST-45`. Each has a terms-snapshot digest: 32
  publisher terms pages, 9 dataset pages and 4 digested capture-failure records. All 45 rulings are Pending, and
  delivery to counsel is pending. 27 tests.
- **BD-016, the pilot outreach packet** (`docs/delivery/pilot_packet.md`) and its append-only outreach log. The log
  records `packet_prepared` only: nothing was sent, and the OT/cyber review request is prepared, not opened.
  OPEN-OWN-03 stays at `p_pilot = 0`. 28 tests; the e2e rejects 15 planted cases and accepts 1 honest control.
- **Details:** each bead's `evidence/<bead>/NOTES.md`.

**Closed workstreams**

- BD-019 closed. BD-018, BD-342 and BD-016 stay open on owner actions: budget values, delivery to counsel, and
  sending the packet.

---

## 18) The close-reason lint, and the certificate defect it found (BD-022, 2026-11-30)

A bead close is the tracker's only claim that a piece of work exists and passed. Until BD-022 nothing checked that
claim: a close could say "done". BD-022 makes the close-reason policy executable. `xtask lint close-reasons` reads the
`br` export, `registries/close_policy.toml` and the repository at each close's commit. It fails a close whose reason
cites no record, test and digest that resolve, or that was made over an open blocker. Its first real run, the
re-verification of the ten closes made before the lint existed, found a product defect: the forecast receipts did
not verify from a clone. Commits: [`90d1d1e`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/90d1d1ee6c63f2945f3025b77d4cc6e0c924e26a)
(the certificate fix), [`6d54176`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/6d54176e2784cc2cd25b775d8b39a98b1bb5506f) (forecast test
isolation) and [`b1e5b07`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/b1e5b07280fb6b301cb95dc3cdd833fd9e571e9f) (the lint).

**Delivered capability**

- **The policy** (`registries/close_policy.toml`). Its `[reason]` table is the rule that forl-vv's RGR lane applies
  for G-VV-RGR-08 and refusal 601 `close_reason_malformed`: at least 20 characters, a reference matching
  `\b(test|record|ci|decision|commit):\S+`, and not a generic word plus filler. It also holds the evidence triple, 7
  registered checks for the non-Rust routes (archive, human record, receipt), per-bead test-target overrides, the
  refusal-specified list, and the 10 pre-lint rows.
- **The lint** (`xtask/src/close_lint.rs`, `xtask lint close-reasons`). It applies rules 1–7 and 10 under 17 stable
  finding keys and writes a sorted JSONL report. Exits follow §69.7: 0, 8, 2, 5 and 6. A close is never treated as a
  gate pass (FE-41): gate-bearing closes are listed apart.
- **Close-time receipts** (`scripts/beads/close_receipt.py`). Each close records every blocker's status at that
  instant in `evidence/<BEAD>/close_receipt.json` and a hash-chained ledger, and refuses while a blocker is open.
  Rule 5 judges blockers from the receipt, not from today's edges, so a blocker reopened after a close does not
  retroactively fail it.
- **Pre-lint re-verification** (`scripts/beads/reverify_pre_lint.py`). It re-runs each earlier close's registered
  check in a `git archive` tree of its record commit. 10 of 10 reproduce. 9 tests.
- **The certificate fix.** BD-014 and BD-015 failed re-verification from a clean tree. The `*.pem` ignore rule had kept
  91 public TSA certificates (trust anchors and receipt chains) out of git, so the forecast receipts verified only on
  the machine that made them. They are committed now, and `.gitignore` admits certificates only.
  `test_bd_015.CleanCheckout` verifies the ledger from a `git archive` of HEAD (0 problems) and fails on any tracked
  PEM that holds a key. The two pre-lint rows name [`90d1d1e`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/90d1d1ee6c63f2945f3025b77d4cc6e0c924e26a) as an overlay for those files.
- **Tests:** `xtask/tests/bd_022.rs`, 47 tests over 38 fixture cases: 9 honest, and 29 planted, so that every finding key
  fails at least once. They cover:
  - every §69.7 exit;
  - agreement with the plan's RGR-08 rule rows (planted drifts in the length, the generic words, the prefixes and
    the filler are each caught);
  - 2,000 generated generic reasons, all failing;
  - record order, which never changes a verdict;
  - a byte-identical report on rerun.

  `scripts/e2e/bd_022_close_reasons.sh` runs six steps. Over the live export: 10 closes, all pre-lint, 0 findings.
- **CI:** `.github/workflows/close-reasons.yml` runs the lint on every push to `main` and every pull request. It is the
  repository's first CI job. (Disabled on 2026-12-01 with the other workflows: FORL uses only rch and dsr.)
- **Details:**
  [`evidence/BD-022/NOTES.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/evidence/BD-022/NOTES.md).

**Closed workstreams**

- None. BD-022 is implemented and its evidence is committed. Its own rule 5 forbids closing it while BD-021 is open.

---

## 19) The crate registry and the dependency lint (BD-023, 2026-11-30)

The plan's 75-crate table (§60.3) and its layer rules (§60.2) are only prose until something checks a real
dependency graph against them. BD-023 transcribes the table into a registry and adds the lint that every later crate
must pass. Commit: [`b1e5b07`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/b1e5b07280fb6b301cb95dc3cdd833fd9e571e9f).

**Delivered capability**

- **`registries/crates.toml`:** 75 rows, the five `forl-dispatch-*` crates counted separately. Each row records:
  - the crate's layer, K tier and codename;
  - its first-slice phase and kLOC budget;
  - its unconditional and feature-gated FORL dependencies;
  - its declared same-layer edges and features;
  - its upstream crates and its island membership.

  A mechanical transcription of §60.3 (`tests/fixtures/bd_023/sec_60_3_deps.toml`) is compared with the hand-written
  registry, with no difference.
- **`xtask lint deps`** (`xtask/src/deps_lint.rs`, `deps_source.rs`) checks three rules:
  - L-1 layer direction: no upward or undeclared same-layer edge, no same-layer or dev-edge cycle, no edge missing
    from the crate table, and no late edge without its feature;
  - L-2: formats are declared only in S0, and S0 does no IO, checked through the dependency closure and the source;
  - L-4: asupersync and `fs-qty` stay confined to their owners.

  The report is a pure function of the registry, the canonicalized `cargo metadata` and a source snapshot, all three
  digested in its header.
- **Tests:** `xtask/tests/bd_023.rs`, 45 tests. `scripts/e2e/bd_023_lint_deps.sh` runs on the live workspace (7 edges,
  0 findings) and on 33 fixtures: 22 planted cases each fail with their named lint and edge or file, and 11 honest
  controls pass.
- **Details:**
  [`evidence/BD-023/NOTES.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/evidence/BD-023/NOTES.md).

**Closed workstreams**

- None. BD-023 is implemented and its evidence is committed. Its close waits on BD-021.

---

## 20) The substrate and material-balance crates, from a parallel stream (2026-11-30)

While BD-022 and BD-023 were being built, a second stream pushed 44 commits straight to `main`, from
[`fceb349`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/fceb349f6c9410e4716ea11df262c1de87accab9) to
[`a9e9bd5`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/a9e9bd5c220a489b47f612a82648772930e73f04). They implement much of the WK0
and M0 substrate, and their test targets are named after beads. They updated no bead, so the tracker does not yet
reflect them. [`fa702b6`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/fa702b60e0a72077c1d175422904b53770a5931d) merges them with the lint
work. The summary below comes from the commit messages, the test target names and one workspace test run at the merge,
in which every test passed. Nobody has yet checked this code against its beads' acceptance criteria.

**Delivered capability**

- **`forl-types`** (about 8,400 source lines):
  - a canonical binary encoding;
  - strict refinery IDs, domain-separated BLAKE3 identities and `Digest32` hash vectors (`bd_029*`);
  - world-scoped temporal stamps and exact clock periods (`bd_030`);
  - the typed refusal catalogue, generated from `registries/refusals.toml` by `scripts/registry/generate_refusals.py`
    (18 rows, 39 subcases, 12 aliases, 3 tombstones; `bd_031*`).

  `forl-types` pins `fs-blake3` from FrankenSim at
  [`9864034`](https://github.com/Dicklesworthstone/frankensim/commit/986403454878a41ae315d4b88664c863264c00d8).
- **`forl-store`:**
  - content-addressed bodies, persisted and verified before storage is acknowledged;
  - a single-writer, hash-chained journal with crash-resumable tail recovery;
  - offline snapshots, backup and restore of verified heads;
  - multi-journal cuts checked against each effect's authorization (`bd_034_1*`).
- **`forl-runtime`:** cumulative job budgets across retries and cancellation (`bd_033_budget`).
- **The material crates:**
  - `forl-basis`: component layouts;
  - `forl-stream`: layout-bound materials, transfers and exact splits (`bd_054`);
  - `forl-balance`: reactions, unit closure with holdup, trace and salt accounts, molecular composition,
    apportionment and realizability (`bd_056*`, `bd_057`, `bd_376*`);
  - `forl-thermo-bridge`: unit energy balances (`bd_056_energy`).
- **Forecast and archive hardening:** forecast counts bound to timely baselines, replay from frozen inputs,
  timestamp-proof checks before admission, serialized registrations, scoring of archived observations, and
  publisher-bound archive manifests with resumable captures.
- **CI:** `substrate-tests` runs on `ubuntu-24.04` and `ubuntu-24.04-arm`. There are also `forecast-tests` and
  `archive-tests`. (All disabled on 2026-12-01: FORL uses only rch and dsr.)

**Merge fixes** ([`3da6e48`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3da6e48aa6d153f945b4ec8d4e11e6c79180cd69))

- `cargo fmt` over 37 incoming files, and five mechanical clippy fixes: four `collapsible_if` (two in `forl-types`'
  refusal registry, one each in `forl-stream` and `forl-store`) and one byte-string literal. The incoming CI ran tests only, never fmt or clippy.
- **Open:** 25 clippy warnings remain, so workspace-wide `clippy -D warnings` still fails. They are
  `result_large_err` (23) and `large_enum_variant` (2), in `forl-runtime`'s budget errors, `forl-balance`'s guard and
  unit step, and `forl-store`'s frame and record enums. The errors carry the full typed `Refusal`. Boxing it changes
  those crates' public error types, and allowing the lints weakens the gate, so the choice is left to the owner.
  `clippy -p xtask -D warnings` passes.
- **§60.3 erratum E-WK0-01.** `xtask lint deps` failed on `forl-stream → forl-types` and `forl-balance → forl-types`:
  §60.3's dependency cells for those crates did not list `types`. Both crates name `Digest32`, `UnitId` and other
  vocabulary that §60.3 homes in `forl-types`, so the cells gain **types**. `registries/crates.toml` cites the
  erratum, and `planning/plan_parts/LEAD_INTEGRATION_LOG.md` records it for owner ratification. 53 of 75 cells omit
  `types`, so later crates may hit the same finding.

**Closed workstreams**

- None. Implemented beads such as BD-029, BD-030, BD-031, BD-033, BD-034.1, BD-054, BD-056, BD-057 and BD-376 stay
  open until each is checked against its acceptance criteria. Most also wait on BD-021 and BD-028.

---

## 21) The first unit operations, TBP grids and origin tracking, from the parallel stream (2026-11-30)

The parallel stream pushed 21 more commits straight to `main`, from
[`2759e98`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/2759e98bc3e57683ee96cdb24480a906426ddc8e) to
[`0c9e390`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/0c9e390fc8a7c294e9873204ad71f8344631efe3). Like the first batch (section
20), they updated no bead. The summary below comes from their commit messages, `crates/forl-unitops/CONTRACT.md`, the
test target names, and one workspace test run after the fmt fix and the erratum. That run passed all 340 tests in 68
test binaries.
Nobody has yet checked this code against its beads' acceptance criteria.

**Delivered capability**

- **`forl-unitops`** (new; K3, codename Pipestill, about 520 source lines; tests `bd_112_*`):
  - the atmospheric-column cut kernel (§16.5). It routes every component and trace account to seven
    independently conserved products: off-gas, naphtha, kerosene, diesel, atmospheric gas oil, atmospheric residue
    and sour water;
  - the VDU wash-zone carryover step (§16.6, BD-112.2), which carries residue and its contaminants into heavy
    vacuum gas oil from an exact, monotone entrainment card. A rate the card does not cover is refused with
    `OutsideCard` (106);
  - `draw::fit_draw`, which fits a single atmospheric draw target on a Q32 grid and returns exact recoveries for
    the column. The `fit_draw` example runs it from a component-rate CSV.
- **`forl-basis` and `forl-stream`, the TBP grids** (`bd_052_*`):
  - exact fine-bin weights from monotone cumulative TBP assay readings;
  - the two TBP grids bound to the refining census of 23 species and six attributed lumps;
  - projection of simulation stocks back to the fine assay grid, with exact allocation receipts.
- **`forl-stream`, crude origins** (`bd_055`):
  - origins are tracked through mass-checked blends, with exact retention and residual re-entry;
  - origin ledgers are split against the actual mass of each material outlet.
- **The distillation train** (9 commits, `665835c` to `0c9e390`; tests `bd_112_column`, `bd_112_material_flash`,
  `bd_112_pumparound`, `bd_112_response`, `bd_112_flash` and an extended `bd_112_vdu`):
  - column draws fitted from the available reflux and pumparound heat duty, and against conservative product mass
    at the ledger's native resolution;
  - successive atmospheric cuts driven by the actual remaining stock, temperature and duty;
  - continuous wash-rate entrainment, with its full material stock transferred to HVGO, and a vacuum flash coupled
    to wash carryover with explicit liquid-only and vapor-only behavior;
  - subcritical pressure–temperature flashes on the molar feed basis (`forl-thermo-bridge`), and pressure-dependent
    equilibrium recoveries turned into conservative vapor and liquid inventories;
  - sub-step dead time and first-order operating response, kept across samples and restarts;
  - an hourly atmospheric-to-vacuum distillation train run and audited from operating inputs (the `distillation`
    example).
- **`forl-qty` and vapor pressure** (`7201e6a`; test `bd_112_pressure`):
  - a new S0 crate, `forl-qty`. It re-exports FrankenSim `fs-math`'s strict `det` functions, pinned at `9864034`, the
    same FrankenSim revision as `forl-types`;
  - `forl-thermo-bridge` evaluates subcritical saturation pressures from characterized Lee–Kesler cards with those
    functions.
- **Forecasts:** ledger-wide observed CRPS against matched forecast companions, coverage reported per entrant, and
  reuse of verified companion admissions.

**Merge fixes**

- `rustfmt` over the 32 incoming files that failed `cargo fmt --check`. Then, on an rch worker, `cargo fmt --all
  --check` exited 0, the workspace tests passed (340 tests, 0 failed), and `lint deps` and `lint unsafe` exited 0.
- **§60.3 erratum E-WK0-02.** After `7201e6a`, `xtask lint deps` failed L-1 `edge_not_in_crate_table` on
  `forl-thermo-bridge → forl-qty` and `forl-unitops → forl-qty`, so `main` was red from that commit on. §61's INV-PS-04
  requires M1 truth kernels to use `fs-math`'s strict `det` functions "re-exported via `forl-qty`", so the two cells
  contradicted the plan's own invariant. Both cells gain **qty**: the plan part, the reassembled plan, the
  regenerated transcription, and `registries/crates.toml`, which cites the erratum. `LEAD_INTEGRATION_LOG.md` records
  it for owner ratification. `forl-unitops` declares the edge but does not call `forl-qty` yet. When a later commit
  made `forl-types` a normal dependency of `forl-unitops` (its `response.rs` names `SimTimeNs`, `Encoder` and
  `C1Float`), E-WK0-01 was applied to its cell as that erratum prescribes.
- **Open:** workspace clippy now reports 26 warnings, the 25 of section 20 plus one `too_many_arguments` (8 of 7)
  on `OriginInflow::split_stream` (`crates/forl-stream/src/origin/split.rs`). Fixing it changes a public
  signature, so it joins the owner decision on the other 25.

**Closed workstreams**

- None. BD-052, BD-055 and BD-112 stay open until each is checked against its acceptance criteria.

---

## 22) The FrankenSim leaf-closure receipt tooling (BD-028, 2026-12-01)

FORL imports 13 crates from FrankenSim, and `forl-types` already pins one of them (`fs-blake3`, at
[`9864034`](https://github.com/Dicklesworthstone/frankensim/commit/986403454878a41ae315d4b88664c863264c00d8)). BD-028
asks whether those crates build and pass their own tests on the pinned toolchain `nightly-2026-08-31`, on native
aarch64 and native x86-64, at one FrankenSim revision. Until a receipt answers that, every FORL crate that consumes
FrankenSim rests on an unchecked assumption. This milestone delivers the tooling that produces and checks the receipt,
and the first x86-64 receipts; the aarch64 half does not exist yet. Tooling commit:
[`59b25cb`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/59b25cbb55a43480e4b9fe5a7ab6693570916e90).

**Delivered capability**

- **The receipt model** (`xtask/src/fsleaf.rs`):
  - one `forl.fsleaf.run.v1` row per `cargo +nightly-2026-08-31 test -p <crate> --locked`, with its counts parsed
    from libtest's own summaries, never from the exit code alone;
  - a per-host leaf manifest whose five arms (`core_hash_leaf`, `direct`, `transitive_core`, `runtime_pin`,
    `dev_pins`) and verdict are pure functions of its rows. `core_hash_leaf` passes only when `fs-blake3` passes
    with its vector tests, and it is reported on its own;
  - a `forl.receipt.v1` record that binds the manifest by digest and carries the full declared job budget;
  - the closure: a candidate passes only when native aarch64 and native x86-64 both pass at the same revision,
    constellation and `Cargo.lock`. A failing entry names its candidate, ISA, crate and arm.
- **Commands:** `xtask receipt fsleaf-checkout`, `fsleaf-row`, `fsleaf-write`, `fsleaf-combine` and
  `verify-fsleaf`. The exits follow §69.7: 2 malformed or no declared budget, 5 unreadable, 8 a finding.
- **The run** (`scripts/e2e/bd_028_fsleaf.sh`):
  - checks that FrankenSim and its seven constellation siblings are clean, read-only and at their pins, before
    the crate runs and again after them;
  - redacts absolute paths from logs and rows;
  - refuses a full scratch disk (`scratch_exhausted`, exit 5) rather than record it as a leaf failure.

  `scripts/e2e/bd_028_fetch.sh` fetches each repository at exactly one commit and clears its write bits.
- **CI:** `.github/workflows/bd028-fsleaf.yml`, dispatch only (disabled on 2026-12-01: FORL uses only rch and dsr). It
  runs the chosen candidates on `ubuntu-24.04-arm` and `ubuntu-24.04`, then combines them. The candidates are:
  - A, `f2cc89fb85`, the plan's printed pin;
  - P, `9864034`, the `forl-types` pin;
  - B, FrankenSim HEAD at dispatch;
  - C, `3a08c11013`, the default.

  A planner step refuses an unknown label, or B without a 40-hex `head`.
- **Tests:** `xtask/tests/bd_028.rs`, 10 tests over `tests/fixtures/bd_028/`. `make_fixtures.py` is an independent
  Python implementation of the verdicts and reproduces the committed fixtures byte for byte:
  - its 7 honest manifests rebuild byte for byte in Rust;
  - each of its 25 planted manifests is refused with its named key and exit. They include a 10-hex revision, a
    crate run as `cargo check`, a dirty or writable checkout, a sibling off its pin, an undeclared budget, a
    retried flaky run, a substituted crate and an emulated host.

  On an rch x86-64 worker, `cargo test -p xtask` passed 135 tests, and `clippy -p xtask --all-targets -D warnings`
  and `fmt --check` were clean.

**The x86-64 receipts** (rch workers, `LocalSelfVerified`; files in `evidence/BD-028/rch-x86_64/`, notes in
`evidence/BD-028/NOTES.md`)

- **B, FrankenSim HEAD `fe92bd766a`: Fail, on `dev_pins` only.**
  - 12 of the 13 crates pass, including `fs-thermochem` (914 tests) and `fs-blake3` with its 2 vector tests.
  - `fs-vvreg` fails `committed_ledger_has_no_orphan_instrument_data_files`. FrankenSim
    [`11efdc795`](https://github.com/Dicklesworthstone/frankensim/commit/11efdc795) committed
    `data/instruments/percussion-reference-ranges.json` without a row in `data/instruments/ledger.tsv`. The gap is
    still there at FrankenSim HEAD `74b4e502e`.
- **C, `3a08c11013`: Pass on x86-64.**
  - C is the last FrankenSim commit before `11efdc795`, and it carries the `fs-thermochem` fix
    [`3e579e7e03`](https://github.com/Dicklesworthstone/frankensim/commit/3e579e7e03).
  - All five arms pass: 13 crates, 2,118 tests, none failed.
  - C was chosen after the B and P results, and its manifest records that reason.
- **P, `9864034` (the `forl-types` and `forl-qty` pin): Fail, on `transitive_core` only.**
  - 12 of the 13 crates pass, including `fs-vvreg` (187 tests), since P predates the orphan file.
  - `fs-thermochem` fails `g3_search_is_deterministic_and_budget_exhaustion_is_explicit`, the test FrankenSim fixed in
    `3e579e7e03` after P. Cargo stopped at that test binary, so the other 5 of its 6 binaries did not run.
  - An earlier run failed the same way but wrote no manifest: a worker's scratch cleaner removed the xtask binary
    before the last row. The script now runs a private copy of xtask.

`xtask receipt verify-fsleaf` accepts all three manifests and their receipts (exit 0).

**Closed workstreams**

- None.
  - No aarch64 receipt exists, so no candidate has a closure.
  - When this section was written, GitHub Actions had queued every run since 2026-11-30 23:44 UTC without starting
    one, and rch refused the one native aarch64 worker a build (20 GiB free against the 40 GiB it requires). The
    current state of both routes is under Unreleased.

---

## 23) Heat recovery, fouling, enthalpy, PH flashes and the desalter, from the parallel stream (2026-12-01)

The parallel stream pushed 8 more commits straight to `main` between 05:22 and 05:39 UTC on 2026-12-01, from
[`aaa0775`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/aaa0775dd84438b74b017f9d517a6fc50aa49bc8)
to [`665c08b`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/665c08bb9bf200479494757734af488a8359d376).
Like the earlier batches (sections 20 and 21), they updated no bead. The summary comes from their commit messages,
`crates/forl-unitops/CONTRACT.md`, the test target names, and one workspace test run after the merge
([`d2c92cc`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d2c92cc43b2813e3877785b95027139ce7ef88d3)). That run passed all 382 tests
in 75 test binaries.
Nobody has yet checked this code against its beads' acceptance criteria.

**Delivered capability**

- **Caloric enthalpy** (`forl-thermo-bridge/src/caloric.rs`, `a21d5b9`; test `bd_112_caloric`, 7 tests):
  - liquid reference enthalpy, liquid and vapor heat capacities, and latent heat at a common anchor, from
    characterized cards;
  - evaluated on the actual phase inventories, including bypass and free-trace stock;
  - the model is declared synthetic: constant phase heat capacities, and enthalpy independent of pressure inside the
    supplied bounds.
- **Flash energy** (`forl-unitops/src/thermal_flash.rs`, `6796aca`; tests `bd_112_thermal_flash`, 3, and
  `forl-thermo-bridge`'s `bd_056_energy`, 6):
  - `thermal_flash` returns each phase's total enthalpy from the exact flash product inventories;
  - it audits a signed heat duty with a first-law energy receipt.
- **Pressure–enthalpy flashes** (`thermal_flash/ph.rs`, `35ac3ce`; test `bd_112_ph_flash`, 8 tests):
  - `flash_inventory_ph` solves for temperature and the phase split from an energy target;
  - the search is bounded, with explicit iteration and integer-joule tolerances;
  - a single participating component gets a saturation-temperature bracket and exact phase weights;
  - every accepted result reports its residual on the actual integer product inventories.
- **Heat recovery and the furnace** (`forl-unitops/src/heater.rs`, `aaa0775` and `11be695`; tests `bd_112_heater`, 5,
  and `bd_112_preheat`, 4):
  - a declared source duty is recovered into the crude;
  - countercurrent exchanger groups run in network order, and fouling changes UA through the plan's
    thermal-resistance relation;
  - both hot returns and cold outlets are in the energy audit;
  - the furnace charges the total outlet-minus-inlet enthalpy once, and accounts for fuel and rejected heat with an
    exact rational efficiency.
- **Preheat fouling** (`forl-unitops/src/fouling.rs`, `8f256ca`; test `bd_112_fouling`, 6 tests):
  - the declared Ebert–Panchal, Panchal or Polley form and its exponents are bound to a card digest;
  - timestamped intervals advance the resistance at held conditions, projected onto the clean-reference floor;
  - cleaning and bundle replacement are explicit state transitions.
- **The desalter** (`forl-unitops/src/desalter.rs`, `665c08b`; test `bd_112_desalter`, 8 tests):
  - crude and admitted pure-water wash are mixed before an exact oil/brine split;
  - the wash response uses the measured wash-to-crude mass ratio, with evaluated temperature, mixing and
    compatibility factors inside the card domain;
  - inorganic chloride salts follow the salt-removal law, and organic chlorine follows its oil component;
  - water carryover has its own recovery fraction, and other aqueous salts and free traces need declared routes;
  - the removal efficiency is capped at 0.99, and the integer weights enforce the cap.
- **The `distillation` example** (`7136559`) now runs fouling, heat recovery, furnace fuel and vacuum duty in one
  audited case. The README gives furnace inlet, absorbed heat and fuel for three synthetic cases. Those numbers are
  the stream's own and were not re-run at the merge.

**Merge check**

- No fixes were needed. On an rch worker, `cargo fmt --all --check` exited 0 and the workspace tests passed (382, 0
  failed). `lint deps` and `lint unsafe` exited 0, and `clippy -p xtask --all-targets -D warnings` was clean. No
  crate manifest changed, so no §60.3 erratum was needed.
- **Open:** workspace clippy reports 60 warnings, up from 26 (section 21):
  - 49 `result_large_err` (45 on functions, 4 on closures), most of them in the new `forl-unitops` modules;
  - 7 `excessive_precision`, 2 `large_enum_variant`, 1 `too_many_arguments` and 1 `collapsible_if`.

  Fixing `result_large_err` boxes public error types, so it joins the owner decision on the earlier warnings.

**Closed workstreams**

- None. BD-056 and BD-112 stay open until each is checked against its acceptance criteria.

---

## 24) Gas-plant design, exact reactions and the hydrotreater, from the parallel stream (2026-12-01)

The parallel stream pushed 4 more commits to `main` on 2026-12-01, from
[`4d3967d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/4d3967d9b39d740386153723287a022b2e02f4e8)
to [`b217f97`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/b217f97aa0471948b569192f7b7148c7a9631726). Like the earlier batches,
they updated no bead. The summary comes from the module docs, the test target names, and one workspace test run after
the merge, at [`69f8f7a`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/69f8f7aba2fde9bf6cccf6e33443e81123bfd815).
That run passed all 424 tests in 80 test binaries: the 382 of section 23 plus the 42 listed below.
Nobody has yet checked this code against its beads' acceptance criteria.

**Delivered capability**

- **Kremser absorbers and strippers** (`forl-unitops/src/kremser.rs`, `4d3967d`):
  - ideal dilute-solute recoveries on equilibrium stages, with both phase flows on one molar basis;
  - the entering solvent or gas is solute-free;
  - the results are solute fractions, which the gas-plant adapter applies with the exact apportioner; they exclude the
    carrier phase's own inventory.
- **Fenske–Underwood–Gilliland shortcut columns** (`fug.rs` and `fug/underwood.rs`, `4d3967d`; test
  `bd_112_gas_numerics`, 13 tests, which also covers Kremser):
  - volatilities are fixed positive values from correlation cards, and feeds are molar;
  - the keys must be adjacent occupied volatility groups, because one Underwood root cannot represent components
    distributing between them;
  - stage counts are equilibrium stages, including a reboiler when the card has one.
- **Gas-plant routing** (`gas_plant.rs`, with `column`, `material` and `quality`, `d8ad7de`; test `bd_112_gas_material`,
  9 tests):
  - molar characterizations drive the property model;
  - the original C0 accounts are split exactly through the absorber and column models;
  - explicit H₂S and COS screens on the actual LPG product. They are acid-gas limits only, not a certificate for
    vapor pressure, water or other LPG properties the slice does not model.
- **Exact attributed reactions** (`forl-balance/src/attributed_reaction.rs` and `attributed_reaction/audit.rs`,
  `3b2813b`; tests `bd_057_attributed_reactions`, 6, and `bd_057_attributed_replay`, 3):
  - a reaction coordinate names an existing material account on one immutable layout;
  - attributed atoms stay attached to their cut and never become fictitious elemental molecules;
  - card preparation checks A·N = 0, and application uses coupled integer µmol extents;
  - an independent replay checks every actual C0 account.
- **Hydrodesulfurization** (`forl-unitops/src/hydrotreater.rs`, with `card` and `kinetics`, `b217f97`; test `bd_114`,
  11 tests):
  - a bounded L1 reactor on actual attributed oil inventory;
  - one characterized nth-order lumped-sulfur law sets the conversion target. Sulfur is in ppm by mass on the incoming
    oil, with an activation temperature, a hydrogen-pressure order, an LHSV exponent and a refractory-inhibition
    term;
  - `forl-basis::StructuralInventory` apportions refractory and ordinary sulfur jointly under the conserved total;
  - the balance layer executes the matching exact HDS columns. Oil sulfur becomes H₂S, the specified H₂ is consumed,
    and its remaining hydrogen enters the same oil cut. Carbon is never a closure slack;
  - other elements, ash, salts and traces pass through unchanged. The slice claims no HDN, aromatic saturation,
    catalyst life or separator characterization.

**Merge check**

- **Formatting.** Nine files from `4d3967d` and `d8ad7de` failed `cargo fmt --check`.
  [`69f8f7a`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/69f8f7aba2fde9bf6cccf6e33443e81123bfd815)
  is rustfmt's output, whitespace and line breaks only.
- **§60.3 erratum E-M1-01**, applied by the stream itself in `b217f97`:
  - `forl-unitops` gains a dependency on `forl-basis` for the structural sulfur split, an acyclic K3→K0 edge
    declared in `registries/crates.toml`;
  - the plan part, the assembled plan, the generated §60.3 transcription fixture, the manifest and the lockfile changed
    together. The assembled plan and the fixture agree with the plan part, and `lint deps` exits 0;
  - like E-WK0-01 and E-WK0-02, it awaits the owner's ratification.
- **Gate.** On an rch worker the workspace tests passed (424, 0 failed). `lint deps` and `lint unsafe` exited 0, and
  `clippy -p xtask --all-targets -D warnings` was clean.
- **Clippy error.** Workspace clippy failed (exit 101) on the deny-by-default `approx_constant` lint in
  `crates/forl-unitops/tests/bd_114.rs`, where ln 2 was written as a 36-digit literal. The fix uses `std::f64::consts::LN_2`, which has the
  same `f64` bits, as two other test files already did. After the fix, workspace clippy exits 0 and the 11 `bd_114`
  tests still pass.
- **Open:** workspace clippy now reports 67 warnings, up from 60 (section 23). The 7 new ones are all in this batch:
  - 4 `excessive_precision` in `crates/forl-unitops/tests/bd_114/kinetics.rs`;
  - 1 `too_many_arguments` in `gas_plant.rs`;
  - 2 dead-code warnings in the test helper `crates/forl-balance/tests/support/attributed_reaction.rs`.

**Closed workstreams**

- None. BD-057, BD-112 and BD-114 stay open until each is checked against its acceptance criteria.

---

## 25) The dependency policy check (BD-025, 2026-12-01)

The plan bans whole classes of dependency: async web stacks, SQL and dataframe engines, graph and ML runtimes, C
solvers, OT write clients, and `chrono`/`time` (§60.5 L-5, §44.10 INV-WAR-5). It requires one package id for
asupersync, `fnx-classes` and each `fs-*` crate, with one FrankenSim revision across all `fs-*` crates (§63.8
L-10). It also requires every non-FrankenSuite crate in production to be admitted with an exact pin and a reason
(§45.7 FE-17). Before BD-025 these rules existed only in the plan, and nothing failed when a manifest broke one.
Commits: [`3734de3`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3734de33e35ea333f63bd8376620f4ef1417cbfc)
and [`0264a2d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/0264a2df9936ec47765c0fcf438b54a7f748a1c8),
which adds the resolved path to public-API findings.

**Delivered capability**

- **`xtask check-deps`** (`xtask/src/check_deps.rs`) resolves each closure (the main workspace, then each island
  workspace present) with `cargo metadata --filter-platform` for the three native targets. Platform filtering
  matters: unfiltered, tokio appears through an emscripten-only edge of `wasm-bindgen-futures` that no FORL target
  builds. The production closure is every package reachable over normal and build edges from a member outside layer
  T. Dev edges and T members are listed in the summary and never count as production. It checks:
  - **crate bans**, by package name, so a renamed dependency (`rt = { package = "tokio" }`) is still caught; and
    **feature bans** (asupersync `sqlite`, Clarabel `sdp*`, the fnx runtime's asupersync integration) on any
    resolved package;
  - **`chrono` and `time`**: a direct dependency; a transitive one entering through a dependency with no
    `[[time_foundation]]` row; and a public item that names either. The public-item check is a `syn` pass that
    resolves `use` aliases and extern renames and follows one level of re-export through a foundation. Its finding
    names the file, the line and the resolved path, for example `fs_evidence::Timestamp, which resolves to
    chrono::DateTime through fs-evidence 0.1.0`;
  - **L-10**: two package ids for a listed name, or two FrankenSim revisions among the `fs-*` crates;
  - **FE-17**: a non-suite crate with no allow-list row, a version other than its pin, or an empty reason.

  Every finding carries its closure, target, source and inverted path (the crate first, then each importer, as
  `cargo tree -i` prints it). Exits: 0 clean, 8 a finding, 2 malformed input, 5 unreadable input, 6 an allow-list
  name that matches two packages in one closure.
- **The policy files:** `deny.toml` holds the bans with their rule ids. `registries/deps_allowlist.toml` admits one
  crate, `smallvec =1.16.6`, which `forl-stream`'s origin tracking uses (section 21). Clarabel stays unadmitted
  while OPEN-OWN-17 is open.
- **The live workspace** passes at all three targets: 11 production members, 150 to 156 production packages, no
  `chrono` or `time` anywhere, one FrankenSim revision, and every allow-list row used.
- **Tests:** `xtask/tests/bd_025.rs`, 50 tests. They run 41 fixture workspaces through the real binary: 33 planted
  cases, each failing with exactly its expected rule and crate, and 8 honest controls. They also check the exit
  codes, byte-identical reports from two directories, and the live workspace. A 400-round property test checks that
  one banned crate added at any depth of a random graph gives exactly one finding, along a valid import path.
  `scripts/e2e/bd_025_check_deps.sh` repeats the fixture runs end to end on an rch worker.
- **Details:**
  [`evidence/BD-025/NOTES.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/evidence/BD-025/NOTES.md).

**Closed workstreams**

- None. BD-025 is implemented, and its evidence is committed. It is blocked by BD-023, which waits on BD-021's aarch64
  receipt.

## 26) Milestone closure and the workspace-lint roster (BD-024, 2026-12-01)

The plan creates its 75 crates across nine milestones and turns on some features and late edges only at later ones
(§60.4, FE-02). The WK0 crates must build alone, and an M0 crate must not reach an M1 crate unless a feature that M1
enables gates the edge. Before BD-024 that schedule existed only as prose: `registries/crates.toml` gave each crate its
first phase, but nothing checked a manifest against the milestone it belongs to. The plan's workspace lints also had no
single owner list and no combined run, so G-WS-01 ("every §60.5 lint online at the milestone") had no command to
record. Commit: [`6985dfd`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/6985dfd646fa367eae674337d4c8ff19499cb226).

**Delivered capability**

- **`registries/milestones.toml`**, transcribed from §60.4: WK0, M0, M1, M2-PILOT, M2-PUBLIC and M3–M6, each with its
  §70.2 ordinal, the crates it creates and the features it enables (`crate/feature`). The M2 branches exclude each
  other; M3 and later include both. One coupling rule: at M5, `forl-world/regional-market` requires
  `forl-market/regional-market` (X2 #26).
- **`xtask lint milestone`** (`xtask/src/milestone.rs`):
  - it cross-checks the manifests against `crates.toml`: each crate's first phase, each feature's phase, a feature
    enabled before its crate exists, and the coupling;
  - per milestone, it computes the closure over the workspace manifests. A normal or build edge to a crate created
    later fails unless it is optional and no enabled feature turns it on. A later milestone's feature fails when
    anything requests it: an edge (dev edges included), a default set, another feature, or a feature the request
    implies in the dependency;
  - `--build` runs `cargo build --locked -p` on exactly the six WK0 crates and fails if any other FORL crate compiles.
    On the live workspace it compiles the six WK0 crates and 149 packages in all, and nothing else from FORL.
- **The workspace-lint roster** (`xtask/src/roster.rs`): 27 rows, one per §60.5 lint L-1…L-11 and per named `xtask`
  lint, each with its owner bead, command, phase, the gates it feeds and its exit mapping. `xtask lint --list` prints
  it with each owner's tracker status. It fails on a duplicate lint id, a missing §60.5 id, an owner closed while its
  command is absent, and an exception code on the wrong row.
- **`xtask lint all [--gate G-WS-01]`** runs each online lint once. At WK0 those are L-1, L-2, L-4, L-5, L-10, the
  L-11 unsafe clause and the milestone closure. The aggregate exit is 5, then 2, then 6, then 8, then 0, and an input
  error is never a pass. A row whose owner bead is still open reports `pending`, never `pass`. With `--gate G-WS-01`
  it writes the `GateRunRef`: scope, configuration (the online lint ids and the digests of the registries, the
  lockfile, the toolchain file and the tracker export), inputs, window and verdict. The predicate digest is `null` and
  the verdict `pending`, because the registered G-WS-01 row lives in `registries/gates.toml`, which BD-086 (M0)
  creates. `xtask lint gate-ref` checks a record's digest against that row once it exists.
- **A registry correction:** `crates.toml` gave `forl-types/verify-core` phase M1. That date was an inference made
  for BD-023, and it was wrong: `forl-types` enables `verify-core` by default from WK0, and §60.4 schedules no phase
  for it. The row now says WK0. Without this change the live workspace failed its own closure at WK0 and M0.
- **Tests:** `xtask/tests/bd_024.rs`, 44 tests. They run 31 generated fixture workspaces through the real binary:
  - 21 milestone cases: 15 planted, each failing with exactly its expected findings (among them the bead's
    `forl-matdb → forl-assay` edge without `assay` and each warrantd → M5 adapter edge without its feature), and 6
    honest;
  - 10 G-WS-01 runs of `lint all`: 9 planted, each failing exactly its expected rows (BD-023's K→E edge and
    same-layer cycle, the M0→M1 edge without its feature, an L-2, L-5, L-10 and L-11 defect, an edge missing from the
    crate table, and an unreadable `crates.toml`, which errors rather than passes), and the honest WK0 stub.

  They also cover the live workspace at every milestone, the WK0 isolated build, the roster rules, the exit
  aggregation and the `GateRunRef` digest check. A 400-round property test draws random member graphs: edges inside a
  milestone's closure pass, one unconditional edge to a later crate fails at that milestone, and the same edge made
  optional, with no feature turning it on, passes. The last two checks run in the 300 rounds whose milestone has a
  later crate (no crate is created after M5, so M5 and M6 rounds stop before the planted edge).
  `scripts/e2e/bd_024_milestone_closure.sh` repeats the fixture runs and the live G-WS-01 run end to end on an rch
  worker.
- **Measured** at `6985dfd` on rch worker `ovh-a` (x86-64): `cargo fmt --check`, clippy on `xtask` with `-D warnings`,
  all 240 `xtask` tests and the e2e exit 0. The WK0 isolated build took 127 s. The live G-WS-01 run has no findings
  and the verdict `pending`. Nothing has run on aarch64, and no one other than the author has verified it.
- **Details:**
  [`evidence/BD-024/NOTES.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/evidence/BD-024/NOTES.md).

**Closed workstreams**

- None. BD-024 is implemented, and its evidence is committed. It is blocked by BD-023 and BD-025, which wait on
  BD-021's aarch64 receipt. The isolated-build receipts for M0 and later belong to those milestones' exit beads.

---

## 27) Registry parsers and the compiled owner-ruling lint (BD-032, 2026-12-01)

Every file in `registries/` was read by whichever tool needed it. BD-001's and BD-002's checks are Python scripts, and
xtask's `lint deps` and `lint milestone` read `crates.toml` and `milestones.toml` with their own code. §60.3 makes the
S0 crate `forl-registry` the one place that parses them, bytes in and typed rows out, so that the S1/V loader and the CI
lint give a file the same verdict. Before BD-032 the crate was an empty skeleton. Commits:
[`c7b7422`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/c7b7422b3da8e8cbcfcdd065abf38f98458bfd24), then
[`66f2450`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/66f24500b6c627e237a850b6536cf20e69e47e2c) after the evidence gate's L-2 failure, then
[`87de553`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/87de55304d1ee60429d9dcb0aa57c82580db558e) for an e2e privacy fix.

**Delivered capability**

- **Twelve typed schemas**, one per registry file plus `tenants`, which is tested on fixture rows until BD-331 writes
  its file. Every parser takes `&[u8]`, refuses unknown fields, reads ids through the §60.9 grammar and returns a typed
  `RegistryError`, never a panic or a partial result. The grammar never normalises zero padding, never treats an
  `INT-…` adjudication citation as an id, and treats a numeric cell in an id field as `BadId`.
- **The crate's own TOML 1.0 reader and canonical writer.** Parsing is the same whatever the key order or layout. A
  Unicode 17.0.0 NFC quick check uses tables generated from Python's `unicodedata`.
- **`load` and `hydrate`.** A registry whose phase is not installed is `NotInstalled`, before its bytes are read.
  Otherwise a failure is 902 `input_schema_unsupported` / `registry_load_rejected`, exit 5, naming the file, row and
  lint id (`registry/…`, `archive/…` or `owner_rulings/<rule>`).
- **`owner_lint::check`** is BD-001's Day-1 checker compiled. The plan, the ADRs, the evidence links and the bead map
  are passed in, so the crate does no IO.
- **BD-002's archive row rules** as load invariants: a duplicate row, an unlisted or duplicate part, a status that
  disagrees with the parts, and a `Captured` row that lists something missing. A mixed-part row loads only as
  `Partial { missing }`.
- **`xtask lint registries`** is the CI entry over the same `load`. For `owner_rulings` it also runs the Day-1 lint.
- **Tests and measurement.** There are 9 IO-free unit tests in the crate and 15 acceptance tests in
  `xtask/tests/bd_032.rs`. They live in xtask because L-2 refuses file and process access in an S0 crate's tests too.
  `scripts/e2e/bd_032_registry.sh` runs them and the CI entry.

  Measured at `87de553` on rch worker `ovh-b` (x86-64):
  - fmt, and clippy with `-D warnings`, passed on forl-types, forl-registry and xtask;
  - all 255 xtask tests and the forl-types and forl-registry tests passed, as did `lint deps`, `lint unsafe`,
    `check-deps` and the e2e;
  - every registry got 10⁴ fuzzed inputs, 120,000 in all, with no panic. The `toml` crate, used as an oracle on 7,500
    of them, disagreed with none. Earlier in development it had found that the reader refused C1 control characters,
    which TOML allows; that is fixed;
  - 11 registries load, and `tenants` is not installed at WK0;
  - the Day-1 replay matches the standalone checker on 8 fixtures;
  - `cargo tree -p forl-registry` reaches only forl-types and fs-blake3.

  Nothing has run on aarch64, and no one other than the author has verified it.
- **What the live registries exposed:**
  - WK0-06 carries a capture-specific budget key, `video_byte_budget`. The capture tool's extra keys are now kept,
    unvalidated, beside strict core fields;
  - WK0-02 lists a `local:` quarantine sub-manifest among its source ids. It is accepted only when it is also one of the
    row's parts.
- **Details:**
  [`evidence/BD-032/NOTES.md`](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/evidence/BD-032/NOTES.md).

**Closed workstreams**

- None. BD-032 is implemented, and its evidence is committed. BD-031, BD-023 and BD-002 block it. Two items are not
  met as written. BD-002 has not published the fixtures needed for the byte-for-byte archive replay. The closing
  command runs from `xtask`, not `forl-registry`. The NOTES list the deviations.

---

## 28) Network execution and the hydrogen chain, from the parallel stream, and their first compile (2026-12-01)

The parallel stream pushed 14 commits to `main` on 2026-12-01 in two batches. The first seven run from
[`18ff621`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/18ff621e0dcdf174f4ca6e719d288e93608c0473)
to [`6922a7c`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/6922a7c8254148ec25764823465527eae8d73e96),
and the second seven from
[`82d661f`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/82d661f48c803bc997fadb26de9bf39676e4788b)
to [`aa2073c`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/aa2073ca72f82a29e081bb7ff4f307c93dadc271).
Every one of their messages says the code was reviewed and parsed but never compiled or run ("native builds/tests
remain pending on an authorized RCH/DSR worker"). `main` did not build from
[`3e92db6`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3e92db6ceedf714a64f2b43159a4d28bea65c69e)
on. The summary below comes from the crates' `CONTRACT.md` files, the commit messages, and the first compile and test
run, which this session made. As in sections 20 to 24, the stream updated no bead.

**Delivered capability: the network executor (first batch)**

- **Plant energy audit** (`forl-balance/src/plant_energy.rs`, `18ff621`; test `bd_120_energy`, 13 tests):
  - recomputes each unit's balance from captured readings;
  - requires exact enthalpy agreement on every internal port, and audits the declared external boundary;
  - keeps the signed plant residual and the cumulative absolute unit residual as two budgets, independent of the
    models' accuracy bands, so opposite unit errors cannot cancel.
- **The unit-kernel interface** (`forl-unitops/src/network.rs`, `3e92db6`; test `bd_119_network`, 11 tests):
  - pinned port contracts and tentative holdups;
  - L0 mixers and splitters whose parameters are bound into their card identities;
  - the exact apportioner splits every material account and the signed energy.
- **The flowsheet executor**, a new crate `forl-flowsheet` (`51dcd30`; test `bd_120_graph`, 12 tests):
  - every inlet and outlet has exactly one owner, and declared tear links must leave a DAG;
  - a bounded sequential-modular fixed point. A tear has converged only when the streams are exactly equal, with every
    account, carry, trace and integer joule; a float norm is not enough. Too few passes refuses 107;
  - opening holdups stay fixed across trial passes, and closing holdups are published only after convergence and
    every audit pass. A failure leaves the input checkpoint untouched;
  - each kernel call charges one work unit. A changed kernel pin refuses 106, and an inlet over its capacity 111;
  - each unit step is audited, then the whole plant: the external boundary, every internal link, and the plant
    energy audit above.
- **The CDU residue recycle** (`b84faba`; test `bd_120_cdu`, 3 tests; example `recycle_cdu`): the existing `CutCard`
  in a mixer loop with one declared tear. The contract's independently calculated fixed point takes 45 passes, and
  the run took 45 passes with an energy residual of 0 J.
- **PT and PH flash adapters** (`network/thermal.rs`, `6b4109b`; test `network_thermal`, 9 tests). PT mode computes
  the signed utility duty and refuses one outside its limits. PH mode imposes pressure and duty, and the prescribed
  duty never absorbs a solver residual.
- **Hydrodesulfurization in a network** (`network/hydrotreater.rs`, `814cff4`; test `network_hydrotreater`, 12
  tests). Hydrogen partial pressure comes from the actual signed-nanomole gas inventory, and the executed reaction
  extents travel with the effluent for independent molecular replay.
- **The hydrogen recycle** (`6922a7c`; tests `network_hydrogen`, 4, and the flowsheet's `network_thermal`, 1;
  example `hydrogen_recycle`):
  - a four-unit graph: gas header, HDS reactor, cooled separator and purge splitter;
  - H₂S and inert N₂ build up in the loop, and the purge fraction changes the H₂ fraction and the conversion;
  - one regression shows that 3 J unit bands cannot stand in for a zero plant budget: two units with 1 J residuals
    each need the plant budgets to admit 2 J.

**Delivered capability: the hydrogen chain (second batch)**

- **Automatic tear selection** (`forl-flowsheet/src/tears.rs`, `82d661f`; `bd_120_graph` grows to 19 tests). It keeps
  the caller's cuts and adds more by a depth-first walk in canonical order over every component. The result is a
  deterministic valid tear set, not a minimum cut.
- **Hydrogen-limited HDS** (`hydrotreater/hydrogen.rs`, `ac2dfe1`; `bd_114` grows from 11 to 16 tests,
  `network_hydrotreater` to 14):
  - `HydrogenPolicy::LimitToAvailable` rounds the available H₂ down to whole reaction quanta and apportions them over
    the requested extents, so a shortage raises product sulfur;
  - zero H₂ gives a domain-checked no-reaction result, without extrapolating the kinetics;
  - the network adapter limits by default. The strict policy is still selectable, and the policy enters the card
    identity.
- **PSA hydrogen purification** (`psa.rs`, `network/psa.rs`, `0255cce`; tests `psa`, 12, and `network_psa`, 7):
  - recoveries come from a pressure–purity grid with monotonicity checks and bilinear interpolation;
  - the actual product must meet the requested purity after the exact split, or it refuses 110.
- **Steam methane reforming and water-gas shift** (`smr.rs`, `smr/solve.rs`, `network/smr.rs`, `ec85ddf`; tests
  `smr`, 11, and `network_smr`, 6):
  - two admitted reactions with ideal-gas log Kp laws;
  - a nested, safeguarded Newton solve under one evaluation budget, then integer extents;
  - the plan's FX-EDR-20 material case.
- **Loaded-solvent amine contact** (`amine.rs`, `network/amine.rs`, `d59f0ae`; tests `bd_117_amine`, 10,
  `network_amine`, 5, and the flowsheet's `network_amine`, 6):
  - a finite-stage Kremser law that absorbs or desorbs;
  - H₂S and CO₂ share one exact rational loading ceiling;
  - the plan's capacity witness: 17.6 kmol uptake and 2.4 kmol slip.
- **The examples**:
  - `hydrogen_recycle` takes makeup H₂ and amine circulation (`99f994e`; `network_hydrogen` grows to 9 tests);
  - `hydrogen_production` connects SMR and shift, a water knockout, PSA, HDS and a separator in a five-unit graph
    (`aa2073c`; test `network_hydrogen_production`, 6).

  All coefficients are synthetic fixture data, as the contracts say. Nothing here is a physical qualification.

**Merge check and the first compile**

- **Three defects kept the code from compiling.** The fixes change no computed value:
  - E0521 in `forl-unitops/src/network.rs` (from `3e92db6`): `bind_card` passed a `&str` domain to
    `Digest32::of`, which takes `&'static str`. Both callers pass literals, so the parameter is now `&'static str`;
  - E0505 in `crates/forl-unitops/tests/network_hydrotreater.rs` (from `814cff4`): a closure with an unannotated reference parameter
    kept its first borrow alive. The parameter type is now annotated.

  Both are fixed in
  [`7eeeff8`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/7eeeff86dfffda7b833774e8e9d8c507190dde36).
  The third:
  - `crates/forl-unitops/tests/psa.rs` (from `0255cce`) had a comma after a struct-update base, which does not parse, although its
    commit says the sources were syntax-parsed. `cargo fmt --check` passed with the file in that state. The comma is
    removed in
    [`522829d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/522829ddf2639d9e0083df9e21b00c7fd94335a9).
- **Formatting.** 17 files from the first batch and 29 from the second failed `cargo fmt --check`.
  [`a75423e`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/a75423edd633a10a554312737b22232b224dae69)
  and [`1ea3444`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/1ea34448e7c1b42b5e94e67074fa8ffd25b97179)
  are rustfmt's output. File by file, their text is unchanged once whitespace, braces, separators and import order
  are set aside.
- **A mis-merge, caught before commit.** The second batch edited text the first rustfmt commit had reflowed. In
  [`74aeb38`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/74aeb3882bdcf86d695fba688163b735d69ae86d)
  git placed the reformatted old `self.reactor.run(..)` call next to upstream's new `run_with_hydrogen_policy(..)`.
  That would have compiled, run the reactor twice and discarded the first result. The same token comparison against
  `origin/main` found it, and the stale statement was removed.
- **Gate at `522829d`**, on rch worker vmi1293453, x86-64:
  - `cargo fmt --check` and `cargo check --workspace --all-targets` are clean;
  - all 706 tests in 102 test binaries pass and none fail. After the first batch alone, 624 passed (at `9b000a8`, rch
    hz3);
  - ten of the 14 commit messages state a test count, and each target has that count, as does the SMR contract's 17;
  - every example invocation documented in `README.md` and the contracts (nine runs) exits 0 with a plant energy
    residual of 0 J;
  - the 100,000 µmol H₂ case removes exactly the specified maximum of 50,000 µmol of sulfur;
  - receipts are identical on hz4 and vmi1293453;
  - `lint deps`, `lint unsafe`, `check-deps`, `lint milestone` and `lint registries` exit 0.
- **Open: workspace clippy.** In warn mode clippy exits 0, but its warning sites rose from 67 (section 24) to 114 after
  the first batch and 134 after the second. A `-D warnings` run stops at forl-runtime's 12 pre-existing
  `result_large_err` errors and forl-stream's `too_many_arguments`.

**Closed workstreams**

- None. BD-114, BD-117 (with BD-117.1 and BD-117.2), BD-119 and BD-120 stay open until each is checked against its
  acceptance criteria.

---

## 29) Registry file loading in `forl-store` (BD-034.2, partial, 2026-12-01)

§60.2 keeps S0 crates away from files, so `forl-registry` (section 27) parses bytes and never opens one. The bytes
have to come from an S1 loader, and until now `xtask lint registries` was the only caller.
[`9b000a8`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9b000a8b5dcbfd1368eed85f97c7a0206d3f4eef)
adds that loader to `forl-store`.

**Delivered capability**

- `load_registry::<S>(dir, installed)` reads `<dir>/<name>.toml` and returns the typed rows, the path read and the
  plain BLAKE3 of the bytes. `load_named` and `load_all` do the same by name, and `installed_phase` reads `current`
  from `milestones.toml` the same way.
- A registry whose phase is not installed is `NotInstalled`, decided before its file is opened, so a later phase's
  file may be absent.
- A missing or unreadable file of an installed registry is 506 `input_missing_or_unreadable`, raised by `forl-store`.
- A parser rejection relays forl-registry's 902 `registry_load_rejected` unchanged (exit 5, raised by
  `forl-registry`). It names the same file, row and lint id that `lint registries` reports for those bytes.
- Tests: `bd_034_2_registry`, 6 tests. They run against the live `registries/`, where 11 registries load and `tenants`
  is not installed at WK0, and against `tests/fixtures/bd_034_2/`: BD-032's planted unpadded premise id gives 902
  `registry/bad-id`, a missing `aliases.toml` gives 506, and `tenants` loads at M3. They pass in the gate at
  `522829d`. Clippy finds nothing in the new module.

**Closed workstreams**

- None. Registry loading is one item of BD-034.2. The projections, as-of reads, vintages and the migration lock are
  not started.

---

## 30) The rights layer of `forl-src` (BD-035, partial, 2026-12-01)

`forl-src` (Fenceline) is FORL's source and licence firewall: every ingest fetch, licence lint and P0 rights
determination, the archive verifier, the rights property test and the G-DATA-RIGHTS-01 record depend on it (BD-062,
BD-092, BD-375, BD-038, BD-048, BD-296). Until this commit it was the empty WK0 skeleton.
[`21c4b04`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/21c4b04e4ff7479915b349f4ecef1e3f18b3fd38)
implements §49.3's rights rules and the affirmative-use layer; the source catalogue and the archive types are still to
come.

**Delivered capability**

- **The licence catalogue.** The eleven `LicenceObligation`s, `LicenceTier` and `RedistributionRight`. An obligation
  id is the Appendix I code (`at:<notice>`, `sa:<licence>`, `nc`, `nd`, `3p:<owner>`, `cp`, `tu`, `sl:<statute>`,
  `k:<key>`) plus `nr` and `nf` for the obligations TIER-C and REF imply, so a `RightsLabel` resolves without global
  state; an id outside the grammar fails closed. The grammar is this commit's choice: the plan names the records but
  not their ids.
- **Lane admission** (§49.8 (g)): a publishable tier carrying `tu`, `3p`, `nc`, `cp`, `sl` or `nd` is LANE-CAL-C,
  and its tier is not demoted.
- **`RightsOps` over `forl_types::RightsLabel`**:
  - `derive` is the union of its inputs (INV-DATA-07). A fit on a `NoFit` input refuses 509 (the `SRC:ASY-04` case);
    a pack refuses 508 for any tenant, wall or obligation other than attribution and a key; redistributing a
    derivative of a `NoDerivedRedistribution` input refuses 509;
  - `confidentiality_view`: two tenants make a label egress-free;
  - rule 3's share-alike conflicts, and rule 5 in full through `publication_verdict` (release licence and rendered
    notices); the binding `publishable_public(lane, guard)` presents neither, so it fails closed on attribution;
    a refusing `GuardCheck` is 513.
- **Affirmative use**: `UseGrant` (validated: only a public-domain or open-licence grant covers every tenant; a
  quarantine-capture grant gives one principal exactly `Fetch` and `Retain`), `use_decision` and its full form
  `decide`. No covering grant is 508 `use_grant_missing`; a covering grant without the act is 508
  `use_action_not_granted`; an act that only revocable grants on changed published terms would admit is 514, while
  `Contract`, `WrittenConsent` and irrevocable grants stand; a recorded revocation removes a grant from its effective
  instant. `check_terms` refuses 514 on a changed terms-page digest.
- **Refusal rows**: 508 `licence_taint` (with the two subcases), 509, 513 and 514 join `registries/refusals.toml`,
  raised by `forl-src` at WK0 with exit 7; the generated catalogue grows from 18 rows and 39 subcases to 22 and 41.
- **Tests**: `bd_035`, 17 tests, including the 10⁴-case monotonicity property with a planted `tu`-dropping derive
  that it catches, both lead decision P3-L4 quarantine cases, and the §49.3 use-grant fixtures. On the x86-64 rch
  worker hz4, at [`2369d17`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/2369d171c19000d8605a44a75fef49c1a41ec422) (this commit merged with origin's `73f002d` and its rustfmt), all 17 pass, as do 723 of
  the workspace's 724 tests, and clippy reports nothing in `forl-src`. On the first run, 16 of 17 passed. The
  failure was a test defect, fixed before the commit: the loop over non-blocking obligations compared whole
  obligations, so `3p:cme` slipped past the `3p:fred` entry.
- **A latent panic in `bd_032`'s fuzz mutator.** The workspace's one failure was `bd_032`'s fuzz test, which panicked
  in its own `tree_string_edit` mutator. That mutator inserted at a string's byte midpoint, and the new rows' text
  moved the seeded walk onto a string whose midpoint falls inside a multibyte character.
  [`afeb4b9`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/afeb4b9c384e3578f99b311e64e9dd750dd1f87e)
  steps back to a char boundary and leaves the parser assertions unchanged. On hz4 the rerun of `bd_032` passes all
  15 tests, including the 10⁴-input fuzz (355 s).

**Closed workstreams**

- None. BD-035 stays open: the `sources.toml` catalogue (`SourceCatalogRow`, its `forl-registry` parser, 508
  `UncataloguedSource`), source vintages, the WK0 archive types, the e2e script, the evidence and the aarch64 run
  are not done.

---

## 31) The source catalogue: `registries/sources.toml` (BD-035, partial, 2026-12-01)

§49.2 makes `registries/sources.toml` the only writer of `SourceCatalogRow`, and INV-DATA-06 forbids fetching a source
without a row. Until this commit the file did not exist: Appendix I listed the 242 sources, but no code could read
them. [`eef26b6`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/eef26b66c05ad7780ac93d6a62c41758fa8337e0) imports them and wires
the file through all three layers: `forl-registry` parses it, `forl-store` loads it, and `forl-src` types it.

**Delivered capability**

- **A mechanical import.** `scripts/registry/import_sources.py` copies every RR5 CSV column verbatim under its CSV
  name and adds Appendix I's D10-v2 Rights and FORL cells, which the plan makes authoritative and the CSV lacks. It
  refuses to write unless Appendix I's copied columns (P, Ver, Status) agree with the CSV for all 242 rows and its
  rows reproduce Appendix I's per-family count table. `--check` reports drift. The result has 242 rows: 142 A, 5
  B-at, 1 B-sa, 88 C, 1 REF and 5 with no data, 72 of them carrying `tu`.
- **The `Sources` schema in `forl-registry`** (owner BD-035, WK0). It is strict: an unknown field, schema version 2,
  another classifier, a bare R5 id without `SRC:`, or a broken row rule is 902 `registry_load_rejected`. The row
  rules are `sources/family-prefix`, `duplicate-row`, `row-count`, `tier-right`, `duplicate-obligation` and
  `duplicate-consumer`. The schema joins `SCHEMAS`, so `xtask lint registries`, `bd_032`'s round trip and TOML-oracle
  comparison, and its 10⁴-input fuzz cover it.
- **`forl-store`** re-exports `Milestone` and the `Sources` types. `forl-src` loads the file through the store
  without its own edge to `forl-registry`, as §60.3 requires: its dependencies are types and store only.
- **`SourceCatalog` and `SourceCatalogRow` in `forl-src`.** A row carries its family, health, verification stamp,
  priority, tier, redistribution right, typed obligations, consumers and CSV text. `row()` refuses 508
  `UncataloguedSource`. A rejected file relays `forl-registry`'s 902, and a missing one `forl-store`'s 506. A payload
  obligation names its own source (`at:SRC:EIA-01`), except share-alike: that names the licence when the CSV does
  (`sa:ODbL-1.0` for GEO-04) and otherwise the source, which fails closed. Like the obligation grammar, this rule is
  provisional.
- **Tests.** `bd_035_catalogue` has 9 tests that check the live file against numbers transcribed from the plan:
  - Appendix I's count table and its Total row, the B-at and B-sa rows, the split of the 72 `tu` rows, and the
    verification totals;
  - §49.2's OPEN-WDG-08 list of unverified P1 rows;
  - lanes and refusals from catalogue rights: 509 for fitting ASY-04, and 508 for packing a TIER-C row;
  - 508 `UncataloguedSource`;
  - the relayed 902 and 506 on fixtures written by `tests/fixtures/bd_035/make_fixtures.py`.

  On the x86-64 rch worker hz3, all pass on the first run: `bd_035` 17/17, `bd_035_catalogue` 9/9, `forl-registry`'s
  unit tests 12/12 and `bd_032` 15/15. `xtask lint registries` loads `sources` at 242 rows.
  The full workspace gate at
  [`e522da5`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/e522da53e2ca5fb2cdd724ec5f48524546564759),
  after the merge in section 32, then passed on the x86-64 worker ts1: `fmt`, `check`, all 778 tests in 108 binaries,
  the twelve documented example runs and every `xtask` lint exited 0. Clippy, still in warn mode, reports no site in
  `forl-src`.

**Closed workstreams**

- None. BD-035 stays open. Still to do:
  - §49.2's typed cadence, lag, history and access fields, which the CSV holds as text;
  - the fields neither source holds: `terms_snapshot`, `archive`, `m0_core`, `licensed_standard` and
    `essential_for`;
  - the `UseGrant` records beside each row, and source vintages;
  - the archive types, the e2e script, the evidence and the aarch64 run.

---

## 32) Claus sulfur recovery and oxygen-limited oxidation, from the parallel stream, and their first run (2026-12-01)

The parallel stream pushed three commits on 2026-12-01: [`45ae96f`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/45ae96fbd0d1100ae1fba685dd2d90d3367cc474),
[`2d498f9`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/2d498f940364e2c7e65378184cb2d08f2f530f44) and [`456950c`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/456950c3eb4347565fa3db1a064e0c1451b449ff).
As with section 28, each message says the code was reviewed and parsed but not compiled or run ("native builds and tests
await an authorized RCH/DSR host"). This session merged them into the source catalogue in
[`7eb7b17`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/7eb7b17814e98fa38ff0489ea464027a4a8dd117). Eight of their files were not rustfmt-clean, so
[`e522da5`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/e522da53e2ca5fb2cdd724ec5f48524546564759) reformats them. It is a layout-only change, checked token by
token against the pushed text. No code change was needed: everything compiled and every test passed on the first run.
The stream updated no bead.

**Delivered capability**

- **Oxygen-limited oxidation** (`forl-unitops/src/oxidation.rs`, `45ae96f`; test `oxidation`, 13 tests):
  - a six-reaction card for H₂S, elemental sulfur, hydrogen, CO, methane and optional ammonia;
  - an explicit fuel priority that consumes only the oxygen actually fed;
  - oxygen limitation, reaction-grain residuals and ammonia withheld for temperature, each reported separately;
  - all unconverted material kept in the effluent.
- **Staged Claus recovery** (`forl-unitops/src/sru.rs`, `2d498f9`; test `sru`, 16 tests):
  - H₂S and SO₂ converted through the admitted Claus reaction;
  - per-stage conversion `max(0, maximum − penalty·(H₂S/SO₂ − 2)²)`;
  - elemental sulfur condensed between stages through the shared `CutCard` routing.
- **The network and the flowsheet** (`network/sulfur.rs` and `examples/sulfur_recovery.rs`, `456950c`; tests
  `network_sulfur`, 6 tests, and `network_sulfur_recovery`, 7 tests). A five-unit flowsheet joins furnace air,
  oxidation, three Claus stages and an incinerator with its own air feed, and reports recovered sulfur, stack SO₂,
  unoxidized sulfur, ammonia and the plant energy residual.
- **The first runs** (in the `e522da5` gate on ts1):
  - The nominal case (`3090000 9000000 1 1600`) recovers 5,811,000 µmol of the fixture's 6,000,000 µmol of sulfur
    (96.85%) and sends 189,000 µmol of SO₂ to the stack, exactly the values the README derived beforehand. The plant
    energy residual is 0 J.
  - With half the furnace air (`1590000`), too little SO₂ forms. The stages' quadratic ratio penalty (coefficient
    0.08) then clamps conversion to zero, so the incinerator sends all 6,000,000 µmol of sulfur to the stack as SO₂.
    That result comes from the characterized model, not from a measurement.
  - With no incinerator air, recovery is again 96.85%, but 126,000 µmol of sulfur leaves the stack unoxidized and
    63,000 µmol leaves as SO₂.
- **Not qualified:** the commits say the fixtures do not qualify kinetics, flame temperature, NOx, the TGTU, sulfur
  phase equilibrium or permit compliance.

**Closed workstreams**

- None.

---

## 33) The WK0 archive types and the quarantine-capture defaults in `forl-src` (BD-035, partial, 2026-12-02)

BD-002's captures land in `registries/archive_snapshots.toml`, and forl-registry already checked that file's row rules.
No code above the registry could read it as anything but text, though: BD-038's verifier and BD-013's per-part record
had no `ArchiveSnapshot` to consume. [`4451c50`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/4451c505b6d33cf6774e4fd7ba82ea54a93ed73f)
adds §49.7's types to `forl-src` and decodes the file into them through `forl-store`.

**Delivered capability**

- **The types.** `ArchiveRegister` holds the designation and one `ArchiveSnapshot` per WK0 number. Each snapshot has
  its parts (`ArchivePart`, with a per-part manifest, terms digest and status), files (`ArchivedFile`), resolved
  `StoreLocator`s and a `SnapshotStatus` derived from its parts. The decode is exhaustive over BD-002's row: if the
  schema gains a field, the decode stops compiling instead of dropping it, and the capture tool's own keys are kept.
- **What the decode types.**
  - The snapshot id must be one of `WK0-01` to `WK0-10`.
  - Sources go under `SRC:`, because §51 never stores the bare acronym, although BD-002's capture tool writes R5 ids
    bare. WK0-02's quarantine-only `local:EIP-FOIA-RY2024` becomes `ArchiveSource::LocalManifest`.
  - The capture time becomes a `UtcInstant` in epoch nanoseconds. A leap second counts as POSIX counts it.
  - Each row's store ids must resolve against the designation.

  A row the decode cannot type is a decode defect, not a refusal code. A file the registry rejects relays
  `forl-registry`'s 902, and a missing file `forl-store`'s 506: `forl-src` never raises 902 (ruled P2R-R1).
- **The catalogue check (INV-DATA-06 for captures).** `ArchiveRegister::check_catalogued` refuses 508
  `UncataloguedSource` for an archived source with no catalogue row. All 16 sources in today's captures have rows.
- **The quarantine-capture defaults.** [`d2e2588`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d2e25885490a285cf4edcc26020d3c600a0ab1fc)
  connects the catalogue to the use-grant layer of section 30. `SourceCatalog::quarantine_capture_grants` gives every
  `tu` row (72) §49.3 use rule 2's default: `Fetch` and `Retain` with basis `QuarantineCapture`, granted to the
  quarantine store's rights-review principal. The grant id `quarantine:<source id>` is this crate's choice; the plan
  names none. A new `bd_035_catalogue` test checks the result against the plan. BD-375's five P0 unknown-terms rows
  (ST-01, ST-02, ST-11, ST-25 and ASY-12, transcribed from the plan) are exactly the catalogue's P0 `tu` rows. On each
  of them the principal's `Fetch` and `Retain` permit. The principal's `Analyze` and `Fit` refuse 508
  `use_action_not_granted`, and an analysis tenant's use refuses 508 `use_grant_missing`: these are lead decision
  P3-L4's two cases. A row with known terms gets no default.
- **Tests.** `bd_035_archive` has 8 tests:
  - Three run on the live register. They check rules and the plan's facts, not counts, because the register grows:
    - every row decodes, its status follows its parts, and its files and `local:` entries name listed parts;
    - WK0-01 is `SRC:EPA-21` and `SRC:EPA-22`;
    - WK0-02 carries `local:EIP-FOIA-RY2024`;
    - the multi-source rows have more than one part;
    - every archived source is catalogued.
  - Five use synthetic fixtures written by `tests/fixtures/bd_035/make_fixtures.py`, each with one defect:
    - two relayed 902s;
    - three decode defects (an unknown store, a capture time in 2300, `WK0-11`);
    - a 508 for an uncatalogued capture;
    - a 506 for a missing file.

  The full workspace gate at `4451c50` passed on the x86-64 worker hz4: `fmt`, `check`, all 789 tests in 109
  binaries, the twelve documented example runs and every `xtask` lint exited 0, and clippy reports no site in
  `forl-src`. The same gate at `d2e2588`, on hz4 again, passed all 790 tests.

**Closed workstreams**

- None. BD-035 stays open. The archive types are delivered; re-hashing bytes against the manifests is BD-038's, and
  counting at least two durable stores waits on OPEN-DATA-03.

---

## 34) Source vintages, the migration lock, the parser-token parity and the rest of BD-035's named tests (BD-034.2 and BD-035, partial, 2026-12-02)

Publishers revise their data, and §49.6 and §49.9 require a revision to be a new vintage. It must never overwrite the
old one, so that an as-of read still sees the vintage that was current at that time. Until now `forl-store` had the
log, CAS and as-of replay of BD-034.1 but no vintage record, and nothing held a durable schema's layout still once
records depended on it. `forl-src` had a catalogue but no path from it to stored bytes. Five commits add the archive
cases BD-035 names, the token-parity test that keeps the catalogue's two decode halves in step, vintages in both
crates, the last plan-named BD-035 test and BD-034.2's migration lock with its §60.9 refusal rows.

**Delivered capability**

- **The named archive cases.** [`42602b4`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/42602b4d4a19b2a978f8e5df73616959de987d27)
  extends `tests/fixtures/bd_035/make_fixtures.py` from two honest rows to ten, one for each of WK0-01 to WK0-10.
  WK0-01 and WK0-02 are written by hand. WK0-03 to WK0-10 are generated with statuses derived as the registry derives
  them: WK0-09 has four sources and a `Partial` part, and WK0-10 is `SourceGone` with its last-seen date and mirror.
  Four planted files cover the plan's remaining cases:
  - a two-part WK0-05 with one part `Partial`, which decodes as `Partial`;
  - a row marked `Captured` while a part is `SourceGone`;
  - a second WK0-09 row;
  - a file in an unlisted part.

  The last three each relay `forl-registry`'s 902, naming the row. `bd_035_archive` now has 10 tests.
- **Parser-token parity** (`sources_parser_token_parity`, P3 C02; [`c2f33a7`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/c2f33a7f211cb1bf9964c00ae199220abfffae20)). The `sources.toml` decode has
  two halves: the tokens `forl-registry`'s parser accepts, and the variants `forl-src` maps them to. `forl-store`
  re-exports the parser's token lists as `source_tokens`, so `forl-src` can compare them without a new dependency
  edge. The comparison covers:
  - tiers (the catalogue's five, now `CATALOGUE_TIERS`, without the tenant-only `TierD`);
  - redistribution rights (`RIGHT_CODES`, without `PrivateNoEgress`);
  - families with their id prefixes;
  - health states, verification methods and consumers.

  For obligations, each of the 11 variants' ids passes the parser's grammar under the right code list, and the two
  grammars agree on 128 probes: every code bare, with a token payload, and with a malformed payload, plus codes neither
  side knows. A token added to one side only fails the test.
- **Vintages in `forl-store`** (BD-034.2; [`3d39b54`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3d39b548335d16cbf4cf75b0f11e37f89ae05ca6)). `Journal::append_vintage` appends a
  `forl.store.vintage.v1` record naming the source, the vintage id and the CAS blob that holds the bytes.
  - It reads the blob back first. A missing blob refuses 506, a damaged one 505 and a stale anchor 502, and in each
    case nothing is appended.
  - A second vintage of one period, or the same vintage with identical bytes, is a new record. Nothing is overwritten.
  - `Journal::vintages_as_of` replays the log prefix through BD-034.1's `project_as_of` into a `VintageIndex`, keyed
    by source and vintage with log order kept. A vintage body that does not decode refuses 902.

  The schema name is this crate's provisional choice, and the vintage schema is not yet declared in the migration
  lock below.
- **Vintages through the catalogue** (BD-035, INV-DATA-06; [`613c799`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/613c7998a1ab276e391954333fe0571a01ce8bf4)). `SourceCatalog::append_vintage`
  records a vintage only for a catalogued source:
  - an uncatalogued source refuses 508 `UncataloguedSource`;
  - a no-data row is refused as a defect with no code, `vintage_without_rights`;
  - store refusals are relayed unchanged.

  Every recorded vintage carries its row's `SourceRights::label()`. A `tu` row's vintage therefore carries `tu`, and
  `use_decision` keeps it in quarantine.
- **`publishable_public_s0_closure`** (X2 #38, in the same commit). The test coerces `publishable_public` to a function
  pointer over forl-types' `LaneTag` and `GuardCheck`, so it compiles only while the signature stays S0. It also checks
  that `cargo tree -p forl-src -e normal` reaches neither `forl-claim` nor `forl-public`. Every test the BD-035 bead
  names now exists, although they are spread over four test files where the plan names one entry point
  (`--test bd_035`).
- **The migration lock** (BD-034.2, §62.1's registry lock, ADR-017; [`e9ae734`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/e9ae7345b47e3973bbbd14959504253c85804b33)). The lock's state is itself
  in the log, as `forl.store.migration.v1` records that `Journal::migration_lock` replays. A durable schema enters it
  `Provisional`, and its layout may change freely until the freeze; each change is a new version.
  - `Journal::freeze_schema` must cite OPEN-OWN-18 and OPEN-R1-04, each `Ruled` with its ADR in the owner-ruling
    rows. Otherwise it refuses 304 `freeze_without_ruling` (exit 7, fix `HumanAct(owner ruling)`), naming each ruling
    still pending. Both are `Default` today, so nothing can freeze, and records under provisional schemas keep
    appending: the fixture lane keeps running.
  - After a freeze, a changed layout without a migration record refuses 502 `schema_change_without_migration`
    (exit 6). With one, a CAS blob read back first, the change is admitted as a new version, and no version is ever
    dropped.
  - A lock decision taken at a stale anchor refuses 502 even when it would append nothing. A lock record that does
    not decode refuses 902, and one that contradicts the lock is rejected on replay with no code.

  `registries/refusals.toml` gains §60.9's 304 `no_grant` row and its WK0 subcase, and `aliases.toml` gains the plan's
  two exact spellings, `registry_lock_unratified` and `migration_lock_held`. The Rust catalogue is regenerated (23
  rows, 42 subcases, 14 aliases). The base row's remedy, `ObtainGrant`, is this change's choice; the plan's other
  301–313 codes arrive with G-WAR-01. The subcase's `HumanAct` remedy was the registry's first, and `forl-registry`'s
  fix table read only `field` and `why`, so `xtask lint registries` rejected it. The table now reads the four
  argument pairs the catalogue generator reads (`field`, `act`, `class` and `why`), requires a variant's own argument
  and refuses another's. BD-032's parity test compares each fix and its argument with the generated catalogue.
- **Tests.** The new tests and their results:
  - `bd_034_2_vintage`, 5 tests: append-only with as-of at an earlier sequence and at an earlier recorded time, two
    records for identical bytes, replay after reopen, the 506, 505 and 502 refusals leaving the head unchanged, and a
    planted malformed record refusing 902;
  - `bd_034_2_migration`, 6 tests: the provisional lifecycle with the 304 under the live rulings, partial and
    ADR-less rulings, a fixture ruling that admits the freeze, the post-freeze 502 and the migrated version with old
    records still decoding per version, the alias spellings, replay after reopen, an undeclared freeze, and two
    planted lock records;
  - `bd_035_vintage`, 4 tests;
  - `bd_035_catalogue`, 11 tests;
  - `bd_035`, `publishable_public_s0_closure` (18 tests);
  - `xtask`'s `bd_032`, `fix_arguments_follow_their_kind`, with three planted mismatches.

  The full workspace gate at `e9ae734` passed on the x86-64 worker ovh-a. `fmt`, the generator's freshness check,
  `check`, all 925 tests in 122 binaries, clippy (warn mode, with no site in the new files), the fifteen documented
  example runs and every `xtask` lint exited 0. The commits were split from that tested tree afterwards, so only the
  top one was tested as a whole. The first attempt failed: the new migration test had four borrow errors, and the
  registries lint refused the `HumanAct` row. Both are fixed in `e9ae734`.

**Closed workstreams**

- None. BD-034.2 still lacks the projection trait and its in-memory index and fsqlite backends, rebuild parity, the
  read-after-commit watermark and the vintage schema's declaration in the lock. As-of here is a replay, not a
  projection read. BD-035 still lacks §49.2's typed cadence fields, the e2e script, its evidence and the aarch64 run.
  BD-031 stays open: its refusal rows remain a provisional slice of §60.9.

---

## 35) Sulfur treatment and fuel utilities, from the parallel stream, and their first run (2026-12-02)

The parallel stream pushed seven commits early on 2026-12-02:
[`426ec7e`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/426ec7ec9bedbd55345388054377315a7cdd6977),
[`507ae1d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/507ae1da2c47e9636439080c165d35eaa4463796),
[`aa98d34`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/aa98d3487341c32f1c09bc68c4128f9fe3221bf9),
[`547162b`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/547162b1e79a90b3a9627e3f5acf79968b66bcf4),
[`4fa6e18`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/4fa6e182c39378d9834c48239ddd797a52740fd8),
[`2260cb4`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/2260cb48d96bd7c82fe94c5807155975fbae19b9) and
[`3c1c6ff`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3c1c6ff537f221371e11dbfd930783aed6941fcb).
As with sections 28 and 32, each message says the code had source review, independent arithmetic and a rustfmt parse,
but that "Cargo execution remains pending on an authorized RCH/DSR host". This session merged them in
[`87fb35d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/87fb35dee46a65f517c6fab01af3c7207c48eb03)
and built and ran them for the first time in the gate for `e9ae734`. They were rustfmt-clean, and no code change was
needed: all 115 of their new tests passed, and the three example runs the flowsheet contract documents reproduced
every value the stream had derived beforehand. The stream updated no bead.

**Delivered capability**

- **Tail-gas hydrogenation and hydrolysis** (`forl-unitops/src/tgtu.rs`, `426ec7e`; test `tgtu`, 17 tests, and three
  more in `network_sulfur`). SO₂, elemental sulfur, COS and CS₂ are converted through admitted reaction columns. The
  conversions are limited by the actual hydrogen and water stocks under declared resource priorities, and
  `TgtuKernel` reports the real residual sulfur with an independent molecular and energy replay. The commit calls it
  "a provisional BD-117.3 slice, not process qualification".
- **Sour-water stripping and amine regeneration** (`sws.rs`, `amine_regenerator.rs` and `network/stripping.rs`,
  `507ae1d`; tests `bd_117_sws`, 10, `amine_regenerator`, 11, and `network_stripping`, 7). Characterized sour water is
  stripped with actual steam, and rich amine is regenerated up to its loading limit. Both are bounded thermal kernels
  for the flowsheet, and the regenerator uses direct stripping steam, not an inferred reboiler.
- **The sulfur-treatment network** (`examples/sulfur_treatment.rs`, `aa98d34`, extended by `3c1c6ff`; test
  `network_sulfur_treatment`, 8 tests and then 13). It has 13 units: sour-water stripping, the furnace and Claus
  train, hydrogen-limited tail-gas treatment, a water knockout, amine absorption and regeneration, lean-solvent
  recycle with a half purge, and incineration. `3c1c6ff` adds an optional return of the wet acid gas to the furnace
  through a second recycle tear (15 units), with the furnace air supplied separately and never inferred.
- **Fuel-gas combustion** (`combustion.rs`, `547162b`; test `combustion`, 13 tests). H₂, CO, H₂S and generic
  hydrocarbon fuels burn in the actual oxygen, allocated by declared priority. Unburned fuel and sulfur stay in the
  products.
- **Fuel dispatch and fired heating** (`fuel_gas.rs`, `network/fired_heater.rs` and `network/utilities.rs`,
  `4fa6e18`; tests `fuel_gas`, 15, `network_fired_heater`, 8, and `network_utilities`, 10). Fuel is dispatched by
  tagged heating value from the actual primary and makeup stocks, with served fuel, surplus, unused supply and unmet
  energy each explicit. The fired heater's useful heat is bounded by the actual formation-enthalpy release, recovery,
  capacity and temperature.
- **Fuel utilities** (`examples/fuel_utilities.rs`, `2260cb4`; test `network_fuel_utilities`, 8 tests). PSA tail gas
  and methane makeup feed a fuel header, a process heater burns the delivered fuel in real air, and the surplus
  joins explicit relief gas in a flare.
- **The first runs** (the gate for `e9ae734`, on ovh-a):
  - `fuel_utilities 99 100 1000000 3000000 284000 951840 1000000 100` gives 3 mol of hydrogen product, 951,840 J of
    delivered fuel, no makeup methane, and 284,000 J of process heat raising the stream from 300 to 500 K. The net
    heat into the plant is −979,931 J and the energy residual 0 J. Each is the value derived in the README and the
    flowsheet contract.
  - `sulfur_treatment 300000 1000000 200000 6000000 256` accounts for all 6,000,000 µmol of feed sulfur: 5,811,000
    µmol elemental, 176,000 µmol in the exported acid gas, 2,000 µmol in the solvent purge and 11,000 µmol of stack
    SO₂. Net heat is 263,314 J after 22 recycle passes, again exactly as derived.
  - With full acid return and 3,178,000 µmol of furnace O₂, elemental sulfur rises to 5,981,457 µmol, and the stack
    carries 16,542 µmol of SO₂ and 1 µmol of unoxidized sulfur, as derived.
  - The README's other command lines (each example's scarcity cases, and full return at the original air rate) were
    not run.
- **Not qualified:** the examples report `lane=synthetic gate_eligible=false`. Their conversion, steam, solvent and
  caloric cards are synthetic, and the commits claim no flame, NOx, electrolyte, boiler or permit-compliance
  behaviour.

**Closed workstreams**

- None.

---

## 36) The in-memory projection, rebuild parity and the read-after-commit watermark (BD-034.2, partial, 2026-12-02)

Readers need indexed state rather than a log replay on every query. §62.5 makes every such index a projection:
- it is rebuilt from the log;
- it is published only after the log acknowledges a record (step 6 of the durability order);
- its digest must match a rebuild (INV-STORE-02).

Until now `forl-store` had only `project_as_of`, which replays the whole prefix for each read. While no fsqlite candidate is admitted, the plan's fallback (KILL-STORE-01, BD-294) is "SQL stays absent; log plus in-memory index serve reads". [`ac5f42c`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/ac5f42cc7fdddf974a815b4b6c53195098f89055) builds that index.

**Delivered capability**

- **The `Projection` trait** has four methods:
  - `watermark`;
  - `apply`, for the record after the watermark only, which refuses any other record with 502;
  - a canonical `digest`;
  - `first_difference`, which names a table and key.
- **`MemIndex`**:
  - Tables: data records by sequence, recovery events, the records of each schema and the corrections of each corrected record.
  - Reads: `get`, `of_schema`, `corrections_of`, `schemas`, `recovered_tails` and `payload`, which verifies CAS bodies.
  - Its digest covers the watermark and every table, so the build order does not change it. The digest domain, `forl.store.memindex.v1`, is provisional.
- **On `Journal`:**
  - `rebuild`, `catch_up` and `publish`;
  - `check_projection`, which rebuilds through the live watermark and names the first differing table and key;
  - `index_as_of`, which replays the records visible at the available and recorded cut-offs into a fresh index;
  - `read_at` (X2 #37), which serves the projection when its watermark has reached the required anchor. Otherwise it replays the acknowledged tail onto a copy, so a read issued after the step-5 acknowledgement never sees the state before it. The live watermark does not move.
- **Tests:** `bd_034_2_projection` has 7 tests:
  - 10⁴ mixed records, with projections published after every append and after every 1,000, both equal to the rebuild;
  - the parity check naming `records`, `watermark` and `recovered`;
  - as-of by sequence and by cut-off;
  - the read between acknowledgement and publication;
  - rebuild after a crash with a torn tail;
  - out-of-order and foreign records refused.
- **Not built:**
  - the fsqlite backend and its parity test;
  - `Checkpoint`, and with it the projection digest a checkpoint records;
  - projection encryption;
  - rebuild job budgets;
  - the e2e script.
- **The gate.** The workspace gate at the code of `ac5f42c` passed on ovh-b (x86-64): fmt, forl-store's tests,
  workspace check, all 932 tests in 123 binaries, clippy in warn mode, and every `xtask` lint exited 0. Clippy's two
  new sites were `manual_is_multiple_of` in the new test. Fixing them changed only that file, and a focused re-check on
  ovh-a (fmt, forl-store's clippy and its 44 tests) passed.

**Closed workstreams**

- None. BD-034.2 stays open.

## 37) The refusal lint and the material crates' rows (BD-031, partial, 2026-12-02)

ADR-005 makes `registries/refusals.toml` the only place a refusal code is defined. INV-OWN-07 is the lint that holds
the crates to it. Until now the roster listed INV-OWN-07 as unimplemented, and the material crates returned 13 codes
(101–108, 110, 111, 917, 923 and 924) that had no row at all, so none of them could become a `forl_types::Refusal`:
`Refusal::new` refuses a code the catalogue does not hold. [`540b3bc`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/540b3bc77be0a276668f382f90e8a93339ab1210) registers those rows and builds the lint. [`ddee3ed`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/ddee3eda97be13a1dd55fd8ac5daba34b5996cd5) adds the
registry's own rules.

**Delivered capability**

- **Rows.** The 13 §60.9 rows and the 8 subcases the crates use, with §60.9 and §13.11 plan text. Fixes follow
  §13.11's remedy column; a host remedy is `Fix::None { why }` with §13.11's text. Three argument tokens are
  provisional, because the plan names none: `attributed_lump` (`NarrowClaim`), `price` and `transform`
  (`SupplyInput`). The catalogue is regenerated: 36 rows, 50 subcases, 14 aliases and 3 tombstones.
- **`xtask lint refusals`** reads each crate's `src/` with `syn`, skipping test code. It checks three kinds of site:
  - `Refusal::new` calls;
  - code tables: `refusal_code()`, `code()` or `const CODE`, paired arm by arm with `subcase()` and `raised_by()`
    (or `SUBCASE` and `RAISED_BY`), with first-match semantics;
  - `FORL-REF-NNN` literals, including those inside macros.
- **What it fails on:**
  - an unregistered code;
  - a reissued tombstone (503, 504, 507) or alias code (604, 708, 811);
  - an unregistered subcase;
  - a raiser outside the applicable `raised_by` set, per BD-031's binding reading (3). A table that states no raiser
    is raised by its own crate;
  - a stale catalogue (its sha256 header against both TOMLs);
  - a fix that prescribes a clamp;
  - an exit outside its family rule without an `exit_exception`.

  A site it cannot resolve statically is a note. Exits: 8 for findings, 2 for unparseable input, 5 for unreadable
  input. The roster row INV-OWN-07 is now implemented. It feeds RG0 (BD-089), not G-WS-01.
- **`forl-store`** states its refusal triple. `StoreError` gains `subcase()` and `raised_by()`, and a test checks that
  `to_refusal()` emits exactly what the table states. `CasError::to_refusal` names each code where it builds the
  refusal.
- **Tests:**
  - fixtures under `tests/fixtures/bd_031/`: planted sites (15 findings and 2 notes, matched exactly), an honest tree
    (none), a planted registry (5), a broken source file, a malformed registry, a stale catalogue and absent inputs;
  - `xtask/tests/bd_031.rs`, 6 tests;
  - the lint's own module, 6 unit tests, including SHA-256 known answers for its hash.
- **The live tree fails.** `lint refusals` exits 8 with 93 findings, all `unregistered_raiser`: the material crates
  raise or relay codes from crates that §60.9's Owner cells do not list. The largest groups are 102 from
  `forl-unitops` and `forl-stream`, 902 from `forl-unitops`' invalid-card errors, and 924 from `forl-stream`. The
  BD-031 comment lists the counts for the lead, who must rule whether to extend the Owner cells or change the crates.
  The live-tree test asserts that these are the only open kind. G-WS-01 does not include the lint; a bare `lint all`
  now fails on it.
- **Not built:** the §41.8 payload types and goldens, the remaining §60.9 rows, fix routes, the `forl-types --test
  bd_031` suite and the `evidence/BD-031/` digests.
- **The gate.** The workspace gate at the code of `540b3bc` passed on ovh-a (x86-64): fmt; the generator check; clippy
  on `xtask` and `forl-store` with no new sites; all 943 tests in 124 binaries; clippy in warn mode with no errors; and
  every other `xtask` lint exited 0. The registry rules in `ddee3ed` change only `xtask`, on which no workspace crate
  depends; a focused check on hz4 (fmt, `xtask`'s clippy with no new sites and all its tests) passed, and the live
  tree still gives the same 93 findings.

**Closed workstreams**

- None. BD-031 stays open.

## 38) The §41.8 refusal payload (BD-031, partial, 2026-12-02)

§41.8 asks every refusal to teach: name its registry row and the fact that triggered it, offer a typed fix, and list
the next actions an agent can take. BD-031 puts the payload types in `forl-types`, below every crate that returns one
(forl-warrant's `check()`, the M0 CLI), with no serde. Until now only the `Refusal` record existed, and nothing could
write or read a §41.8 payload. [`9e7762d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9e7762d5b9a7b36d10d4bd4d6c277368eeb1b1ac) adds the types.

**Delivered capability**

- **Types** (`crates/forl-types/src/refusal_payload.rs`): `RefusalPayload { code, key, subcase: Option<SubcaseKey>,
  exit, what, fix, alternatives, next_actions, registry_row }`; `Fix = Verb(ActionCall) | HumanAct { act, role } |
  None { why }`; `ActionCall { verb, args, cli }`; `NextAction { call, why }`, serialized flat. `registry_row` is
  derived from the code and subcase. A parsed `registry_row` that disagrees with them is refused.
- **JSON without serde.** `JsonValue` is a strict RFC 8259 reader with a compact writer. The reader refuses comments,
  trailing commas, duplicate names and lone surrogates, and caps input at 1 MiB and 64 levels. Numbers keep their
  literal text. The four §41.8 payloads (112, 510, 401, 311), copied verbatim into the test, parse and re-render as
  their plan text without its layout whitespace. A `None` subcase has no `subcase` key.
- **Canonical form.** `RefusalPayload` is a `CanonicalRecord` (`forl.refusal_payload.v1`): a version byte, then the
  compact JSON. The reader refuses any other spelling of the same payload, so it round-trips through `Verified`.
- **The catalogue check.** `check_registered` resolves the code, key, subcase and exit with the same emittability rule
  as `Refusal::new`, now a single function, `emittable_row`, extracted from `resolve` without changing its behaviour.
  112 and 510 pass; 401 and 311 have no row yet.
- **Typed-error conversion.** `RefusalPayload::try_from(&e)` works for each BD-029 error type and for envelope errors.
  - `GradeToken::parse("WCS")` gives 112 `grade_token_bare_name`, exit 3. 902 `canonical_decode_rejected` (exit 5) and
    505 `derived_id_mismatch` (exit 8) also convert. Each keeps its registered host remedy and the original text.
  - 511 `strict_string_parse` does not convert on its own. Its remedy, `SupplyInput { original_text_cell }`, needs
    a route (the retry call), which BD-196.3's `fix_routes.toml` will supply. Until then `from_refusal` takes the
    route from the caller, and refuses a fix that does not carry out the registered remedy.
  - An unregistered error is refused rather than given a guessed code.
- **Tests:** `crates/forl-types/tests/bd_031_payload.rs`, 9 tests.
- **Readings for the lead.**
  - BD-031 calls `JsonValue` an object "with sorted keys". But the 112 payload's `args` list `grade` before `as_of`
    and must re-render byte-identically, so objects keep their member order.
  - BD-031 says the conversion keeps the raiser, but §41.8's payload has no raiser field.
  - Provisional: the JSON spelling of `Fix::None` (`{"why":…}`), omitting an empty `next_actions`, the verb and role
    grammars, and the schema name.
- **Not built:** rows 401 and 311 and the remaining §60.9 rows, fix routes (BD-196.3) and `evidence/BD-031/`.
- **The check.** It ran at the code of `9e7762d` on vmi1153651 (x86-64) and passed:
  - fmt;
  - `cargo tree -p forl-types` with no serde;
  - `forl-types` clippy with no sites in the changed files, and all its tests;
  - the workspace check, and all 954 workspace tests in 125 binaries;
  - `lint deps`, `unsafe`, `milestone` and `registries` (with its planning inputs) and `check-deps`, which exited 0.

  `lint refusals` still exits 8 on the same 93 raiser findings.

**Closed workstreams**

- None. BD-031 stays open.

## 39) The registry lint reads through the store's loader (BD-034.2 and BD-032, 2026-12-02)

`xtask lint registries` is the CI entry of the registry load check. It read each file itself, and for a missing file
it wrote out its own refusal, `{"code": 506, "key": "input_missing_or_unreadable", "exit": 5}`. That copy did not
come from the catalogue, named no raiser, and could drift from the loader. `lint refusals` cannot see a code written
inside `json!`. [`d283d90`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d283d90c362092b3a38294124a8110334cabe36d) has the lint read through the store.

**Delivered capability**

- **`forl_store::read_registry_file(name, path)`** is the loader's read for an explicit path, as `--file NAME=PATH`
  names one. A missing or unreadable file is `RegistryLoadError::Unreadable`, whose `to_refusal()` is the registered
  506 raised by `forl-store`. `load_registry` and `load_named` read through it, with no change in behaviour.
- **`lint registries`** reads each file through it. For a missing file it records the store's own refusal (code, key,
  subcase, exit, raiser and text), so the 506 matches what the loader raises for the same file. One helper renders
  both that 506 and the relayed 902. xtask now depends on `forl-store`, and on `forl-types` as a normal dependency.
- **Tests:**
  - `forl-store`'s `an_explicit_path_reads_through_the_same_506`;
  - `xtask`'s `lint_registries_reports_each_file_with_its_registered_refusal`, the first test that runs `lint
    registries` as a binary. A file that loads exits 0; BD-032's planted refusals file is the 902
    `registry/unknown-field`, exit 8; a missing file is the store's 506, exit 5; and 5 outranks 8.
- **The check.** It ran on vmi1152480 (x86-64), at the code of `d283d90` with an earlier form of the new xtask test,
  and passed:
  - fmt and the workspace check;
  - the `forl-store`, `forl-src` and `xtask` tests;
  - every lint except `lint refusals`, which still gives its 93 findings.

  Clippy then flagged three `clone`s in the new test. After they were fixed, fmt, clippy (no sites in the changed
  files) and `bd_032` (17/17) passed on the same worker.

**Closed workstreams**

- None.

## 40) The §60.9 P1 rows in the refusal catalogue (BD-031, partial, 2026-12-02)

BD-031's acceptance requires every §60.9 P1 row (the subcase table that the P1, P2R and P3R rulings added) to be
registered with its raisers, exit and fix. It also requires the named 201, 211, 212, 302, 403 and 405 subcases to
round-trip with their typed remedies. Before this change the catalogue held 36 rows and 50 subcases, only those the
material crates already raised. [`65534ce`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/65534cecb2d1a3fd785e1be81c7500b83b11cc9c) registers the rest.

**Delivered capability**

- **The catalogue** (`registries/refusals.toml`, regenerated into forl-types) has 57 rows and 96 subcases.
  - 21 new parent rows: 201, 208, 211, 212, 213, 301, 302, 303, 311, 401, 403, 405, 512, 601, 703, 704, 705, 714, 804,
    821 and 832.
  - 46 new subcases: every P1 row except `planner_fitted_at_truth_theta`, whose raiser cell names no crate, plus the
    named main-table subcases.
  - Raise sites outside the Owner cells carry their own raisers: xtask's `check-licence` for the 508, 509 and 512
    subcases, xtask's archive verifier for 601 `same_machine_rehash`, and forl-store's append hook for 304
    `key_class_not_durable`.
  - Each entry quotes its §60.9 line. A remedy the plan does not name is marked "Implementation mapping
    (provisional)".
- **Row 112's base remedy** is now `SupplyInput { field: assay }`, the remedy §41.8's own 112 payload routes to
  (`assay_show`). Under the payload's fix rules the old `Fix::None` could not carry out that payload. The
  `grade_token_bare_name` subcase keeps its host remedy.
- **Tests:**
  - forl-types `bd_031`: the named subcases round-trip with their remedies; the out-of-cell raise sites resolve only
    for their own raisers.
  - `bd_031_payload`: all four §41.8 payloads pass the catalogue check, and each rebuilds from a registered refusal
    with its own fix.
  - xtask `bd_031`: `every_section_60_9_p1_row_is_registered` reads §60.9's P1 table and checks 68 keys for code,
    class, exit, raisers and remedy.
- **The check.** It ran on vmi1153651 (x86-64), and its result is pieced together from two runs:
  - The first run was interrupted inside xtask's `bd_032`, after 111 binaries had passed (934/934, all five new or
    changed tests included), with fmt and clippy clean.
  - A second run on the same tree, verified by manifest, covered the rest: xtask `bd_032` 17/17; `lint deps`, `unsafe`, `milestone` and
    `registries` (refusals: 153 entries) and check-deps exit 0. It ran on vmi1152480 because vmi1153651 had no
    free slot. `lint refusals` still exits 8 on the same 93 raiser findings, which await the lead's ruling.

**Closed workstreams**

- None. BD-031 stays open. Still open:
  - row 314;
  - the remaining non-P1 §60.9 rows;
  - the entrant remedy routes (BD-196.3);
  - command-level raisers;
  - `evidence/BD-031/`.

## 41) The registry lint joins the roster (BD-032, 2026-12-02)

`xtask lint registries` was the only implemented lint with no roster row, so `xtask lint all` never ran it, although
§60.9 says the registry load check "runs as a CI lint". [`c03c704`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/c03c70413057d2b7ad817b9275e35cc155c8d583) wires it in.

**Delivered capability**

- **A roster row** `registries`: owner BD-032, online at WK0, exit per §69.7. It feeds no gate, because G-WS-01 is
  "every §60.5 lint" and §60.5 does not list the registry lint. A bare `lint all` runs it; `lint all --gate G-WS-01`
  does not, so the gate's predicate is unchanged.
- **`lint all --inputs DIR`** passes `--inputs` through to `lint registries`, so its owner-rulings check can read
  the planning stand-in on an rch worker, which gets no `planning/`. `lint milestone` keeps its `--build`. One helper,
  `roster::extra_args`, holds both rules.
- **Tests:**
  - the unit tests `extra_args_per_command` and `feeds_parse` (the row exists, BD-032 owns it, and it does not feed
    G-WS-01);
  - xtask `bd_032`'s `lint_registries_is_an_online_roster_row_outside_g_ws_01`, which runs `lint --list` as a binary.
- **The check.** The check ran on ovh-a (x86-64): fmt clean; xtask clippy with no sites in the changed files; every xtask test
  green, including xtask lib 40/40, `bd_024` 44/44 (G-WS-01's online set unchanged) and `bd_032` 18/18. The script's
  later `lint --list` and bare `lint all` steps did not run, because of a bug in my check script (a variable unset
  on the worker), so the passthrough is shown by the unit test, not yet end to end.

**Closed workstreams**

- None. BD-032 stays open, blocked by BD-031, BD-023 and BD-002, with its test location awaiting a ruling.

---

## 42) The G-DATA-SNAP-00 arm 00a record (BD-013, 2026-12-02)

G-DATA-SNAP-00 is FORL's proof that the ten vulnerable public corpora were preserved before they could disappear. Its
arm 00a asks that each corpus be `Captured`, or `SourceGone` with its mirror's bytes held, in one operator-owned
non-scratch copy with its manifest committed, and EP 724 before 2026-12-31. The archive runbook could check one row at
a time; nothing judged the ten together or wrote the gate record. [`4cf7880`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/4cf7880287e887f6d77995d5e8b2a677eeec2fbb) adds `record` to
`scripts/archive/forl_archive.py`, the bead's "G-DATA-SNAP-00 evidence check".

**Delivered capability**

- **`forl_archive.py record`** checks, in the e2e order of the bead:
  - the budget (919);
  - all ten WK0 ids, one row each: a missing row is Pending and refused (506), and a second row is 902;
  - every row through the existing `check`, read from the intake the row names (WK0-08's FE-37 quarantine intake):
    - a count that differs from the index is 505 (exit 8);
    - a missing terms snapshot or rights link is 506;
    - a file listed under a SourceGone part with no mirror is refused, and so is a mirror capture labelled Captured;
  - at least two counted copies per row, counted only under a designation that passes BD-002's predicate;
  - no archived byte in any file git tracks.
- **The record.** It then reports:
  - the two counts with their denominators (accounted for, and archived outside git with bytes), never summed;
  - the SOURCE_GONE, Partial and lost lists and the EP 724 deadline line;
  - the verdict: Pass, or Fail under "SOURCE_GONE plus mirror; never fabricate", with the exclusions from the
    bead's consumer table;
  - the 00b copy evidence with BD-038's appended link rows (never a 00b verdict);
  - the `GateRunRef`. Its scope is the BLAKE3 of the canonical sorted rows, so row order does not change it, and
    the raw registry file is a separate input receipt.

  The record, the archive and gate logs and the controls are appended, never rewritten. The view
  `G-DATA-SNAP-00.md`, a gate page under `docs/delivery/`, is generated. A refusal writes nothing and prints the census with each
  problem on one line.
- **Tests:** `scripts/archive/test_bd_013.py` runs 23 cases on real bytes in a fresh work directory, with nothing
  mocked. Every planted defect in the bead is refused with its exit code, nothing is written, and a problem names
  it:
  - a single copy, a count mismatch, a missing terms snapshot or rights link, a scratch store;
  - a substituted file under SourceGone, a duplicate row, a missing row;
  - archived bytes in a tracked file.

  The honest, scoped, held-mirror, multi-part, Partial, deadline and row-order cases each pass with the expected
  counts. `scripts/e2e/bd_013_snap00.sh` runs the controls, then the record on the real register.
- **The live census** (real register and intake, 9.3 GB re-hashed) is refused, exit 5:
  - accounted for 9/10 (no WK0-05 row);
  - archived outside git 4/10 (WK0-02, -03, -07 and -08; 5,247,769,659 bytes);
  - 5 rows Partial;
  - every object of all nine rows re-hashes;
  - EP 724 met its DESIGN target.

  No store is designated yet, so every row is a single copy. It also finds that `evidence/BD-010/sitreps.jsonl`
  equals WK0-07's generated metadata object, against §49.7's "no file in git is part of a snapshot". That is left
  for an owner decision; the check was not changed to pass it.

**Closed workstreams**

- None. BD-013 waits on BD-289's copies (OPEN-DATA-03 by 2026-12-15), BD-008.1's WK0-05 capture and the sitreps
  decision. Its closing evidence comes from an e2e exit 0 and an independent verifier.

---

## 43) Durable copies of the WK0 captures (BD-289, partial, 2026-12-03)

Each WK0 capture sits in one operator-owned intake: one copy, which is not yet durable. Arm 00b of G-DATA-SNAP-00
asks for every capture in two independent durable stores, re-hashed from each, and BD-038 re-hashes those copies
from a second machine. Nothing made the copies. [`74f9a51`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/74f9a516fc31515d80c29be6daa3bbcee1281a2d) adds `copy` to `scripts/archive/forl_archive.py`,
the bead's "durable copies evidence check".

**Delivered capability**

- **`forl_archive.py copy`.** It runs in the bead's order, and every check before the copy refuses before a byte
  moves:
  - the budget (919) and a declared machine-identity source;
  - one row per WK0 # (902);
  - BD-002's designation, with every store mounted;
  - each row's intake re-hashed against its committed manifest. A row that differs is refused with 505, nothing of
    it is copied, and it is routed to its capture bead.
- **The copy.** Rows are copied in §49.7 capture order. Each object is written to the store's `.staging/`, fsynced
  and verified, then published at `blake3/<aa>/<hex>` by an exclusive rename, so a final name only ever holds
  verified bytes. An object already there with other bytes is refused with 505 and never overwritten. A rerun
  rewrites nothing.
- **Quarantine.** `tu` rows and parts (WK0-08, WK0-02's FOIA part, WK0-09's ASY-12) go under an owner-only
  `quarantine/` subtree. A store that cannot hold it is refused for those parts with 506 and copies nothing for
  them: a symlink, another owner, no modes, an ACL, or a volume mounted with ownership ignored.
- **The re-hash.** Each copy is re-hashed from the store, never from the intake. A differing copy is 505 naming the
  store, the snapshot, the first differing file and its part.
- **The record.** Only stores whose copy re-hashes equal are appended to the row's `stores`; no other field of the
  register changes, and that is checked twice. It writes one JSONL line per row and store, and one receipt per store
  carrying the copy machine's identity digest for BD-038.
- **Tests:** `scripts/archive/test_bd_289.py` runs 21 cases on real bytes. The second store is on a second
  filesystem, a mounted HFS+ image, because BD-002 refuses two stores on one filesystem. They cover:
  - the honest copy, idempotence, a renamed store, SourceGone with and without a mirror, Partial, multi-part and
    quarantine;
  - planted defects, each refused and named: a flipped byte in a store, in a part or in the intake; a missing
    file; scratch stores; four insufficient designations and one shared filesystem; an existing object with other
    bytes; a copy SIGKILLed mid-write; a symlinked or `noowners` quarantine store; a duplicate or missing row; no
    budget or machine identity.

  A mutation check breaks eight pieces of the copy one at a time, and the tests catch all eight. The runbook (`docs/delivery/wk0_archive.md` §3) documents the run, and `scripts/e2e/bd_289_durable_copies.sh`
  runs the controls, then the copy on the real register.
- **Found on the way.** macOS mounts a user-attached volume with ownership ignored by default, so an external drive
  as delivered cannot hold the quarantine copies. The runbook says to turn that setting off on both stores.

**Closed workstreams**

- None. No store is designated yet (OPEN-DATA-03, decide_by 2026-12-15), so the real copy has not run, and the e2e
  on the real register refuses before any copy. BD-038's verifier must also learn to read the `quarantine/` subtree.

---

## 44) The 2011 Refinery ICR is `Captured` (BD-004, 2026-12-03)

WK0-01 was `Partial` on five regulations.gov docket documents, EPA-HQ-OAR-2010-0682-0082 through -0086. The public
`DEMO_KEY` allows 10 API calls a day, and the 2026-12-01 resume used its quota on the six before them (section 9
records the first capture). [`8847e79`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/8847e791cb7d8cc434dfdb1c70261dc5e0af3957)
records the third resume, `FORL_ICR_RESUME=1 scripts/e2e/bd_004_icr.sh` on 2026-12-03, still with `DEMO_KEY`.

**Delivered capability**

- **WK0-01 is `Captured`.** Both parts are `Captured`, and nothing is named missing.
  - Five API calls (`?include=attachments`, one per document) succeeded with no 429. They brought 15 files from
    `downloads.regulations.gov`: a `content.pdf`, an `attachment_1.pdf` and an `attachment_1.xlsx` for each document.
  - The 39 objects archived earlier were re-hashed and reused. The `Partial` row was superseded, and the capture log
    records a `row_superseded` event.
  - The row now holds 269 files (58 raw and 211 CSV), 1,532,331,700 bytes, manifest
    `blake3:449ad967…`. EPA-22's index count is 57, all captured; the row's is 58.
- **Extraction.** The resume re-ran both extractors over the three Access databases. They gave the same 211 CSV
  digests and the same agreement digest (`blake3:7ed22c56…`). The docket PDFs and workbooks are archived raw.
- **Checks.**
  - The registry diff touches only WK0-01, which gains 20 files.
  - `test_bd_004.py` passes 17 of 17.
  - The named check (`icr_capture.py check`) exits 0 with `arm_00a: pass`. It was re-run in a clean checkout of
    `8847e79` and gave byte-identical output. Its `arm_00b_gap` stays true: the row has one copy, in the intake.
  - `evidence/BD-004/NOTES.md` has the new digests and counts.
- **BD-013's arm 00a record, re-run at `8847e79`.** WK0-01 now counts as archived: 5 of 10 archived (WK0-01, -02,
  -03, -07 and -08) and 9 of 10 accounted for. WK0-04, -06, -09 and -10 are `Partial`, and WK0-05 has no row. The
  record is still refused, as before (exit 5):
  - no WK0-05 row (506);
  - no durable store designated (506), so every archived row has a single copy;
  - `evidence/BD-010/sitreps.jsonl` is a byte copy of WK0-07's object in git.

**Closed workstreams**

- None. BD-004's acceptance is met on the capture side. The bead stays open for an independent verifier to re-run
  the named check.

---

## 45) The gate register (BD-086, partial, 2026-12-03)

A gate run cites the predicate it was judged under by digest (§66.1, FE-41). G-WS-01's runs and BD-013's arm 00a
record had nothing to cite: no `registries/gates.toml` existed, so `lint all` wrote a null `predicate_digest` and
the 00a record said "pending". [`5bffe38`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/5bffe3857ac0dc329fd9155da5b42a9985ff1f12) adds the register and its generator
and wires both consumers to it; [`bebc9b1`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/bebc9b1a98c01ca5ee33e4e065d5719269db9102) adds its typed schema and §70.7's prose arm.

**Delivered capability**

- **`registries/gates.toml`**, generated by `scripts/gates/gen_gates.py` from the plan:
  - one row per canonical gate id: the 240 ids of §64.5 and §66, the same set the plan's own `check_gates.py`
    reads, plus 12 keys that only §70.17's index names. The index-only keys register no predicate and fail closed;
  - per row: section, phase, kind letter and claim kind, the predicate text, its digest, the owner, the fail-to
    and the arms with their phase, producer beads and disposition. There are 126 arms: the 125 in the index table,
    plus G-GYM-01:M2. §70.7 registers that one in prose, since its producer (BD-344.1) is a `br` child the
    generated index does not list. The generator reads it only while those sentences are still in the plan;
  - the digest is the BLAKE3 of the predicate text's UTF-8 bytes, as `b3sum` prints it. The text is the plan cell
    with `\|` unescaped, NFC, whitespace runs collapsed and trimmed. G-WS-01's digest equals the one BD-024's tests
    computed independently;
  - the 87 §66.9 rows are marked `predicate_authority = "summary"` with the Part that holds the authoritative
    predicate. 13 rows the plan only cites (G-DISC, PD-01 to PD-08 and four others) carry a note and no digest;
  - aliases (`GATE-Q001`, `G-GYM-09`, `G-SUB-*` and the rest), §66.7's splits, the retired id and five id-less
    rows are recorded beside the rows;
  - the header names the two plan parts and their BLAKE3, never a path. `--check` exits 8 with 505
    `digest_mismatch` and names each drifted row; malformed plan input is 902 (exit 5).
- **The schema.** `forl-registry` loads the register like every other registry file (`schemas::Gates`). Each row's
  digest is recomputed in Rust, so the Python generator and `forl-types` agree on all 239 digests or the load is
  refused. Every refusal is a 902 `registry_load_rejected` with its own lint id: `gates/predicate-digest`,
  `gates/duplicate-id`, `gates/duplicate-arm`, `gates/claim-kind`, `gates/predicate`, `gates/summary-home`,
  `gates/alias`, `gates/gate-count`, `gates/split`, `gates/pointer`, `gates/index-arm`, `gates/index-only`, plus the
  generic bad-value, bad-id and unknown-field ids.
- **The consumers.** `xtask lint gate-ref` and `lint all --gate G-WS-01` now bind the registered digest.
  `forl_archive.py record` puts the registered G-DATA-SNAP-00 digest into its `GateRunRef`, after checking arm 00a
  is registered and recomputing the digest. A hand-edited digest is 505 (exit 8); a missing arm or text is 902.
- **Tests.**
  - `scripts/gates/test_gen_gates.py`: 27 cases (14 honest, 13 planted). They check the ids against
    `check_gates.py`, recompute digests independently, pin a literal BLAKE3 vector, and cover phases, kinds, arms,
    cited-only and summary rows, aliases and splits, rerun determinism and `--check` on the committed file. The
    planted cases are drift naming exactly one row, a hand-edited digest, a deleted, duplicated or ghost row, kind
    Q, an empty predicate, a doubled arm, a missing plan file, the prose arm's sentence edited away, and the table
    listing the prose arm too. A mutation check broke ten pieces of the generator one at a time, and the tests
    caught all ten.
  - `scripts/archive/test_bd_013.py` gains 5 register cases: no register, an edited digest, arm 00a dropped, the
    text dropped, and two rows.
  - `xtask/tests/bd_086.rs`: the live load with every digest recomputed; xtask's reader against the typed row;
    `lint gate-ref` 0 on the registered digest and 8 on a stale one; one planted register per lint id, through the
    library and through `lint registries`.
  - `bd_032` now loads, canonically round-trips and fuzzes the register like the other registry files.
  - At `main` `25f1337` (rch `ts1`): `bd_086` passes 8 of 8 and `bd_032` 18 of 18, `cargo check --workspace
    --all-targets` exits 0, and clippy reports no site in these files. At `26d435b` (rch `vmi1153651`) the same two
    suites pass again, and `cargo clippy -p xtask --no-deps -- -D warnings` exits 0.

- **Found on the way.** Every producer binding in the register matches the bead graph: each producer bead exists,
  carries the `gate:` label and is phase-eligible. The one bead label with no registered arm was BD-344.1's
  `gate:G-GYM-01:M2`, which exposed the prose arm the first generator missed.
- **A regression of ours, fixed.** `bd_032`'s `archive_row_rules` had failed since
  [`4cf7880`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/4cf7880287e887f6d77995d5e8b2a677eeec2fbb) (section 42). The test pins
  the BLAKE3 of the Python checker its fixture verdicts came from (`tests/fixtures/bd_032/bd002_crosscheck.jsonl`),
  and that commit changed `forl_archive.py` without re-deriving them. Its check ran only the Python suites, so the
  failure went unseen until this slice's Rust run. The five fixtures' 902 verdicts were re-derived with the checker
  as `bebc9b1` ships it, the way `make_fixtures.py` derives them. All five are unchanged, so only the pinned
  digest moves.

**Closed workstreams**

- None. BD-086 stays open for the forl-vv types, `gate_runs.toml`, L-GATE and L-PRED. One deviation is recorded on
  the bead: the register keeps one digest per gate, which all of its arms share.

---

## 46) L-GATE over the gate register, and the GateRunRef arm check (BD-086, partial, 2026-12-03)

§71.2 rule 4 requires every canonical gate and phase arm to have exactly one phase-eligible producer bead carrying
its `gate:` label. Until now that was checked by a one-off script. [`bebc9b1`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/bebc9b1a98c01ca5ee33e4e065d5719269db9102) makes it a lint over
`registries/gates.toml` and the `br` export. It also adds the half of L-PRED that a `GateRunRef` can be checked
against: the arm.

**Delivered capability**

- **`xtask lint gates [--root DIR] [--gates FILE] [--issues FILE] [--installed PHASE] [--all-phases]`**
  (`xtask/src/gate_lint.rs`):
  - a row with no arms, or with an arm-less index binding, is a target, and so is each arm;
  - a label resolves through a row id, an exact alias, or `GATE-<X>` read as `G-<X>`. A label naming no row is
    `gate/unresolved-label`, and an arm the row does not register is `gate/unregistered-arm`;
  - for each target: `gate/no-producer` (no carrier), `gate/late-producer` (every carrier starts after the
    target's phase), `gate/one-producer` (more than one phase-eligible carrier), `gate/producer-label` (§70.17 names
    a producer that does not carry the label) and `gate/bead-phase` (a carrier with no readable `phase:` label);
  - a pointer row (§66.9's "Pointer to G-…") is covered through its target. An epic that carries the same label
    as its own child is folded into the child (§71.2 rule 5);
  - label findings are always due. A coverage finding is due when its target's phase is at or before the
    installed milestone (`registries/milestones.toml`, or `--installed`), and `--all-phases` makes every finding
    due. Exit 0 clean, 8 on a due finding, 5 on an unreadable input or a refused register (its 902 summary names
    the lint id and row), 2 on bad usage.
- **L-PRED's `GateRunRef` half.** `xtask lint gate-ref` now also checks the arm. It must be null or an arm
  registered on the row; any other arm exits 8 and names the registered arms. Per-ISA and per-path detail goes in
  `configuration` or `scope` (P2R ruling R1-13). The digest check is unchanged.
- **Live result.** At `main` `25f1337`, `xtask lint gates` on the live tracker covers 323 targets with 0
  findings and exits 0: 14 epics fold into their last child, and 5 targets are reached through pointer rows.
  `--all-phases` gives the same.
- **Tests.** `xtask/tests/bd_086_lgate.rs`, 10 tests: the live tracker, with every target at exactly one producer
  under `--all-phases`; an honest graph built from the register; and planted faults. The faults are a deleted
  §70.17 key row (INV-RT-03, naming BD-042), a removed M0 producer label (not due at WK0, due at M0), a late
  producer, a second producer, an epic folded into its child, labels through aliases and `GATE-`, an unregistered
  arm and an unknown key, a pointer row whose target loses its producers, a carrier with no phase label, and the CLI
  exits (8 on a due finding, 5 with `gates/predicate-digest` on a planted register). The last test covers the
  `gate-ref` arm check: registered arms and null pass; an unregistered arm, an ISA in the arm and a stale digest
  fail with 8, and a non-string arm with 2. All 10 pass at `25f1337` and again at `26d435b`.

**Not done**

- L-PRED's acceptance-text half. Of the 317 label-to-predicate pairs on the live tracker, 161 bead texts quote
  the registered predicate verbatim and 156 do not. Before a lint can tell drift from paraphrase, the owner has to
  rule what binds an acceptance to its predicate: a verbatim quote, or a digest citation.
- §65.4 lint 6, `forl-claims.json`, `xtask check-forl-claims`, `gate_runs.toml` and the forl-vv types. The roster row
  "L-GATE, L-PRED, §65.4 lint 6" stays out of `IMPLEMENTED`.
- A scoped disposition in place of a producer. The register records none (every binding names producers), so
  L-GATE accepts none.

---

## 47) `xtask archive verify`: the second-machine re-hash of the WK0 archive (BD-038, partial, 2026-12-03)

The ten WK0 corpora are disappearing public data. G-DATA-SNAP-00's arm 00b asks that every capture re-hash, from a
second machine, in at least two independent durable stores. Before this change the lint roster named
`xtask archive verify` (BD-038) and no command existed. [`bebc9b1`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/bebc9b1a98c01ca5ee33e4e065d5719269db9102) builds it.

**Delivered capability**

- **`xtask archive verify`.** It runs in the order the bead fixes, and each step refuses before the next.
  1. **Job inputs.** The machine-identity source (`macos-platform-uuid`, `linux-machine-id` or `file:PATH`) and the
     copy machine's identity digest must both be declared. Without them the run is not a 00b receipt (exit 2).
  2. **Decode.** The rows are read only through forl-src's decode, which relays the store's 506 and the registry's
     902 (exit 5).
  3. **Second machine.** Equal identity digests, under the domain tag `forl.archive.machine.v1`, are 601
     `same_machine_rehash` (exit 8).
  4. **Designation.** BD-002's store-designation predicate runs on the resolved mounts: no intake or store on scratch
     storage; at least two stores, on distinct devices and filesystems, on two media, one of them off-site, all
     operator-owned; sentinels that re-hash. A failure stops the run before a byte is read.
  5. **Re-hash.** Every file of every row is re-hashed in every store the row names, at `blake3/<hh>/<hex>`. Each
     part's manifest and the row's union manifest are then recomputed from the observed bytes, in the capture tool's
     canonical form. A missing object is 506 (exit 5) and a mismatch is 505 (exit 8), each naming snapshot, store and
     path.
  6. **Counts and receipt.** "Accounted for" and "archived" stay two separate counts. Only a run where all ten pass
     yields the 00b receipt (a `GateRunRef`) and its link row for BD-013's record (`--out`, `--append-to`).
     The receipt carries the registered G-DATA-SNAP-00 predicate digest from the gate register (section 45). It
     must pass the check `lint gate-ref` runs before anything is written, and without the register nothing is
     written.
- **The live register** is refused with 506 `store_designation_insufficient`, because no durable store is designated
  until OPEN-DATA-03 is ruled (BD-002). That is the correct fail-closed result.
- **forl-registry** refuses a file listed for a `SourceGone` part that has no captured mirror
  (`archive/source-gone-substitute`, 902), so nothing is put in a gone source's place.
- **The refusal catalogue** adds xtask as a raiser of rows 505 and 506. BD-038's acceptance and the roster row's
  "exception: 505, 506, 601" ask for this; it is marked provisional.
- **Tests:** `tests/fixtures/bd_038/make_fixtures.py` writes two content-addressed stores with real bytes, the
  planted stores (a flipped byte, a missing object) and the planted registries. xtask `bd_038` checks:
  - the canonical form against every live committed manifest (9 rows, 70+ parts);
  - the honest pass, with the two counts kept apart;
  - the flipped byte found and named (505, `xtask`, exit 8);
  - the missing object (506) outranking a mismatch;
  - an edited file list;
  - nine rows that do not pass;
  - the substituted file refused at decode;
  - the designation's one-filesystem, scratch and too-few-stores refusals, with scratch roots seen through a
    symlink;
  - a quarantine row and part, read from each store's `quarantine/` subtree and only there;
  - the machine-identity digest against the copy tool's pinned vector;
  - the 00b receipt: with the registered digest it passes the GateRunRef check, and with a stale one it fails
    with 8;
  - the CLI's job-input, same-machine and designation refusals.
- **Quarantine.** BD-289's copy writes `tu` rows and parts into each store's owner-only `quarantine/` subtree, and
  the verifier re-hashes them at `<store>/quarantine/blake3/<hh>/<hex>`.
- **Found on the way.** On rch's ts1, which reaches its checkouts through a symlink, the designation test's scratch
  case failed: the store side was compared canonically and the root side as written. Both sides are now
  canonical. The CLI was not affected, because it canonicalizes its scratch roots when it builds them.
- **The check.** `bd_038` passes 16 of 16 at `main` `25f1337` (rch `ts1`) and at `26d435b` (rch `vmi1153651`).
  At `26d435b`, `cargo check --workspace --all-targets` and `cargo clippy -p xtask --no-deps -- -D warnings` exit 0.
  At `25f1337`, a live `archive verify` exits 5, as it must while no store is designated.

**Closed workstreams**

- None. BD-038 stays open. The real 00b run needs:
  - BD-002's stores and the OPEN-DATA-03 ruling (by 2026-12-15);
  - BD-289's copy receipt;
  - BD-013's record for the link row.

---

## 48) `xtask lint wip`: the WIP budget on active allocation (BD-037, partial, 2026-12-03)

The plan retired the hard phase lock (refusal 507) and replaced it with a soft budget: no more than 15% of active
allocation on work two or more phases ahead of the current phase (§70.2 rule 2; FE-04, FE-41). It is the guard against
E030's drift, where late-phase crates closed while the M0/M1 gates stayed red. The lint roster named
`xtask lint wip` (BD-037) and no command existed. [`bebc9b1`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/bebc9b1a98c01ca5ee33e4e065d5719269db9102) builds it.

**Delivered capability**

- **`xtask lint wip`** reads an append-only allocation log (`{ts_utc, bead, kind, amount, source}`, kind `AgentHours`
  or `Compute`) and the tracker, and computes the share over the rolling 7 days ending at `--at`.
  - **Phases** come from crate ownership: a bead's phase is the highest first phase in `registries/crates.toml` among
    its `crate:` labels, else its `phase:` label. The current phase is the lowest phase whose exit bead is open
    (`exit:WK0` … `exit:M6`; the M2-PILOT exit never holds M3 back).
  - **Declared sources.** Each kind's source is declared before the run (`--source KIND=NAME`). An undeclared kind,
    or a charge from another source, refuses with exit 2. No share is computed, and none reads 0%.
  - **Units.** Shares are per kind. The combined share needs a conversion declared before the run
    (`--conversion`); without one it reads `[U]`. The 15% and 25% thresholds apply to each kind and to the combined
    share when it exists.
  - **Thresholds.** Above 15% the record warns and names each ahead allocation (bead, kind, amount, phase, how far
    ahead). Above 25% it writes the BET-18 signal and records whether the M0 gate is open. Both exit 0; the budget
    never refuses (FE-29; §69.7).
  - **Deadlock.** When no bead in the open M0/M1 blocker closure has closed for more than 14 days, the BET-18 kill
    record is written. It carries the closure's digest and the fallback "owner ADR that re-scopes the blocked gate".
  - **Beside the share:** the allocation to the active critical path (the current exit and what it blocks on), each
    declared research allocation with its rationale and charged allocation, the aged blockers, and the window's close
    count as a diagnostic column only.
  - Amounts are integer milli-units; each share is an exact rational with a rounded percentage. `--record` appends
    the weekly record to a JSONL file.
- **Tests:** `xtask/tests/bd_037.rs` over synthetic trackers and logs, plus the committed fixture week in
  `tests/fixtures/bd_037/`. The cases are the bead's test plan:
  - a 16% week warns and names the allocation;
  - the honest 20% control is a warning, not a refusal;
  - a 26% week writes the signal with the M0-gate flag;
  - exactly 15% does not warn, and exactly 25% warns without a signal;
  - an undeclared source refuses, and per-kind shares need no conversion;
  - splitting one ahead task across 1 to 10 beads, closing an exempt task, reclassifying a mis-tagged archive task
    and deferring a close all leave the share bit-identical, while two planted close-count measures are each caught;
  - a week of effort on an open ahead blocker shows before it closes;
  - a 15-day deadlock writes the kill record, and 14 days does not;
  - exempt allocation stays out of the numerator;
  - phase derivation (an M2 crate is three phases ahead of WK0);
  - the CLI on the fixture week.
- **The check.** `bd_037` passes 15 of 15 at `main` `25f1337` (rch `ts1`) and at `26d435b` (rch `vmi1153651`),
  with the same workspace check and `xtask` clippy as section 47.

**Closed workstreams**

- None. BD-037 stays open:
  - the allocation log's real source is not fixed by the plan ([U]; the owner declares it);
  - the §72.2 rule 8 job budget is not declared by the command;
  - `lint all` passes the tracker export on (section 49) but has no passthrough for the allocation inputs, so a
    bare run reports the row as an error (exit 2);
  - BD-101's `forl doctor` warning surface is M0 work;
  - closing evidence comes from an independent verifier.

---

## 49) FrankenSim leaf closures on both ISAs, E-WK0-01 for forl-emissions, and G-WS-01's predicate digest (BD-028, BD-023 and BD-024, partial, 2026-12-03)

BD-021 closed on 2026-12-03, which removed the wait on a native aarch64 host. Per owner direction, aarch64 work
runs on the dsr build host `mmax` (Apple M4 Pro). BD-028's candidates ran there, so every candidate now has receipts
on both ISAs. The same day, `main` went red on BD-023's own transcription guard, and G-WS-01's `GateRunRef` gained
the predicate digest that BD-086 registered.

**Delivered capability**

- **BD-028 on aarch64.** `scripts/e2e/bd_028_fsleaf.sh` ran unchanged on `mmax` (`aarch64-apple-darwin`, native)
  from FORL `24f05b9`'s tracked tree. FrankenSim and its seven constellation siblings were fetched read-only by
  `bd_028_fetch.sh`, and the budget was 6 cores, 16 GiB, 300 minutes and 40 GiB. cargo ran on `mmax` itself, in the
  environment dsr's native builds use (`RCH_DISABLED=1`, `RCH_CARGO_WRAPPER_BYPASS=1`,
  `RCH_CARGO_WRAPPER_ORIGIN=rch`); no `[RCH]` line appears in any log.
  - C (`3a08c11013`): **pass**. All five arms pass. All 13 crates pass: 2,118 tests, 0 failed, with the same
    per-crate counts as on x86-64. The crate runs took 340 s, against 1,978 s on the x86-64 worker.
  - B (`fe92bd766a`, FrankenSim HEAD when the x86-64 runs were made): fail. `dev_pins` fails on `fs-vvreg`'s
    `committed_ledger_has_no_orphan_instrument_data_files`, the same upstream ledger gap as on x86-64; 2,039 passed
    and 1 failed.
  - P (`9864034548`, the pin `forl-types` and `forl-qty` use): fail. `transitive_core` fails on `fs-thermochem`'s
    `g3_search_is_deterministic_and_budget_exhaustion_is_explicit`, as on x86-64; 2,063 passed and 1 failed.
  - Every per-crate count equals the x86-64 count, and `verify-fsleaf` accepted each manifest and receipt on `mmax`.
- **The closures.** `xtask receipt fsleaf-combine` joins one manifest per ISA, naming the files.
  `verify-fsleaf` checks each closure with its manifests and receipts, and `receipt validate` checks each receipt.
  These ran on Linux rch workers that produced none of the manifests.
  - C's closure is **pass** (`closure-C-3a08c11013/closure.json`, BLAKE3 `763cd560…fa10`). It binds both manifests,
    FrankenSim `Cargo.lock` `01f7e883…0b85` and the seven constellation pins. The job ran on `ovh-a` and again on
    `vmi1153651`, and both produced a byte-identical closure.
  - B's and P's closures are well-formed Fail closures that name the failing arm, `dev_pins` and `transitive_core`
    (`4c6421ac…d59b` and `1e4432ee…c6f9`). Their combine, `verify-fsleaf` and both `receipt validate` runs exit 0, and
    `bd_028` passes 10 of 10, in one job on `ts1` at `main` `b5e6287`. That checkout held the parallel session's
    uncommitted edits, none in xtask's receipt or fsleaf code; `NOTES.md` records the tree diff's digest.
  - BD-028 has no open blocker. Its close waits on an independent verifier, because the same agent wrote the tooling
    and ran every leg. Moving the `forl-types` and `forl-qty` pins from P to C (INT-cc3-14) is the owner's decision.
- **§60.3 erratum E-WK0-01 for `forl-emissions`.** The parallel stream's `72db014` gave `forl-emissions` a direct
  `forl-types` edge (it names `Digest32`, `Encoder`, `ReferenceKind`, `SimTimeNs` and `UnitId`) in its manifest and
  in `registries/crates.toml`. It did not change the crate's §60.3 cell, so BD-023's `deps_transcription_complete`
  failed on `main` from then on. E-WK0-01 prescribes the fix ("each is corrected when its crate lands"). The plan
  part, the reassembled plan (one line), the regenerated transcription, the integration log and the registry comment
  changed together. `bd_023` passes 45 of 45 again.
- **`lint all` passes its tracker export on.** It took `--issues` but did not pass it to the rows that read the
  tracker. On an rch worker, which never receives `.beads/`, close-reasons therefore exited 5. Both close-reasons
  and wip now get `--issues`. On a worker, close-reasons then reports BD-021's and BD-022's `close_commit` records as
  unresolvable without git: it fails closed, never open. The wip row still exits 2 without an allocation log, and
  archive verify exits 2 without a designated copy machine.
- **G-WS-01's `GateRunRef` with its digest.** At `main` `25f1337` (rch `ts1`, clean tracked tree), `lint all --gate
  G-WS-01` wrote a record carrying the registered digest `f925e612…51a0`, and `lint gate-ref` exits 0 on it. L-1,
  L-2, L-4, L-5, L-10 and the milestone closure exit 0 with no findings. Each is pending, because its owner bead is
  not closed. The L-11 unsafe clause passes, since BD-021 is closed. The verdict is pending, never a pass. The scope's
  source digest was recomputed from git: the 498 tracked files plus `crates/.DS_Store`, a gitignored Finder file
  that rch had synced. `.rchignore` now excludes `.DS_Store`.

**Checks**

- At `main` `7c6106d` plus these changes, on rch `vmi1153651`:
  - `cargo check --workspace --all-targets --locked`, `cargo fmt -p xtask --check` and
    `cargo clippy -p xtask --all-targets --no-deps -- -D warnings` all exit 0;
  - `cargo test -p xtask`: 325 passed, 1 failed;
  - `xtask lint deps` and `check-deps` exit 0.
- The one failure is BD-031's `live_tree_registration_is_clean`. The parallel stream's crates raise codes they are
  not registered for, and `forl-clock` raises 944, which has no row in the plan's §60.9 catalogue. Those are
  plan-level decisions, and this work did not touch them.

**Closed workstreams**

- None. BD-028 and BD-023 stay in progress, and BD-024 stays open. Each close needs an independent verifier, because
  these were implemented and checked here. BD-024 also waits on BD-023 and BD-025.

**Representative commits**

- [`47ee427`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/47ee427d42062bf41db47659eb5d1123ecd8e2de) E-WK0-01 for `forl-emissions`
- [`4a44983`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/4a44983a9bb3b42779d3ede1d8c11b69b544b879) `lint all` passes `--issues` on; `.rchignore` skips `.DS_Store`
- [`26d435b`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/26d435b988bae55615d604caee970d639bf8dbc1) the G-WS-01 `GateRunRef` at `25f1337`
- [`809ac11`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/809ac1137c96a259019909d9d42c9df937e378aa) BD-028's aarch64 receipts and closures

---

## 50) FrankenSim pinned at C, and the first closes on independent verification (BD-023, BD-025, BD-028, BD-040, BD-024; G-WS-01 passes at WK0, 2026-12-03)

BD-023, BD-024, BD-025 and BD-028 had been implemented and left open, each waiting on BD-021 and on an independent
verifier, and the conditional BD-040 waited on BD-028's verdict. BD-021 closed on 2026-12-03. Fresh-context verifiers, which had not written the code, then checked each bead's acceptance
criteria against the code at a named revision. They re-ran its tests from a clean clone on the dsr host `mmax` and
planted their own defects. Their checks closed five beads, and their findings fixed three defects in BD-024's gate before it closed.

**Delivered capability**

- **FrankenSim pinned at C.** `forl-types` (`fs-blake3`) and `forl-qty` (`fs-math`) now pin FrankenSim
  `3a08c11013`, the one candidate whose BD-028 leaf closure passes on both ISAs. P (`9864034548`), the previous pin,
  fails `transitive_core`. Plan §59.2 admits a revision only on a passing closure, and §59.3 (INT-cc3-14) admits one
  revision for every `fs` crate. `fs-blake3` and `fs-math` are byte-identical at P and C, and `Cargo.lock` changes in
  its two `fs` source lines only.
  - On `mmax`, from a clean clone plus the patch: the workspace check passes, `forl-types` and `forl-qty` pass 94/94,
    and `check-deps` reports 0 findings.
- **BD-023 closed.** The verifier met every criterion:
  - `bd_023` passes 45/45;
  - the live `lint deps` run has 0 findings over 75 rows, and the transcription has 0 differences;
  - its own K→E, M0→M1, L-4 and L-2 plants on copies of the live tree each fail with the named lint id.
- **BD-025 closed.** Every criterion was met, and `bd_025` passes 50/50.
- **BD-028 closed.** The verifier checked every acceptance line against the committed manifest and receipt JSON:
  - `verify-fsleaf` reports no problems on all three closures, and `receipt validate` passes all six receipts;
  - re-combining each candidate's manifests gives a byte-identical closure;
  - eleven tampered copies of the evidence were each refused;
  - its own aarch64 re-run of C matches the committed manifest on all 13 rows.

  One gap is noted: B's and C's manifests record no pinned prefix.
- **BD-040 closed NotTriggered** for the selected candidate C. `evidence/BD-040/disposition.jsonl` records C's scope
  as NotTriggered. B (FS HEAD, `dev_pins`) and P (`transitive_core`) are Fail scopes that FORL does not pin,
  recorded NotActivated. Adopting either, or any later revision, opens a new scope. The close cites BD-028's test
  through a `[[target_override]]` row in `registries/close_policy.toml`.
- **`forl-registry` reads `[[target_override]]`.** Its typed close policy refused unknown keys and did not know the
  table, so the new row would have broken `lint registries` and the store's registry load: two parsers of one file
  disagreed. It now parses the table and refuses a malformed or duplicate row, and `bd_032` tests both.
- **G-WS-01, from the BD-024 verifier's findings:**
  - The gate's verdict now counts only rows online at the milestone. Before, L-3, L-6, L-7, L-8 and L-9 held it at
    `pending` forever at WK0. Rows that are not online go to `not_due_rows`.
  - A lint whose owner closes before its phase starts joins the gate at once (P3R-R1 ruling 5). Before, it sat in
    `not_due_rows` unrun while the gate could pass.
  - A command that serves rows of several gates (`check-claims`: L-6 for G-WS-01, INV-RET-01 for G-RET-01) runs with
    `--only` for the selected rows, so one gate's finding cannot fail the other.
  - `bd_024` now checks the GateRunRef's predicate digest against `registries/gates.toml`, includes a pass/pending
    pair, and covers the early-landing case.
- **BD-024 closed, and G-WS-01 passes at WK0.** After the three fixes, the verifier found every criterion met at
  `e203fff` (`bd_024` 45/45), and BD-024 closed. With every owner of a WK0 row closed, `lint all --gate G-WS-01` at
  `main` `2e5d49c` reads `pass`, exit 0:
  - L-1, L-2, L-4, L-5, L-10, the L-11 unsafe clause and the milestone closure pass;
  - L-3, L-6, L-7, L-8 and L-9 are not due;
  - the predicate digest is the registered one, and `lint gate-ref` matches it
    (`evidence/BD-024/gate_run_ref-2e5d49c.json`).

  Every earlier G-WS-01 record read `pending`.
- **The close-reason lint over `main`.** It needs git history, which rch workers never get, so it ran on `mmax` from
  a public clone. At `0bd2afb` it reports 16 closes and 0 findings.

**Checks**

- Every code change above was checked before its push on `mmax`, from a fresh clone of `main` plus only that change.
  The commit messages give the exact commands and counts.
- The rch x86-64 confirmation run of the pin move was still queued when this section was written. The rch fleet was
  saturated.

**Closed workstreams**

- [BD-023](https://github.com/Dicklesworthstone/franken_oil_refining/blob/main/.beads/issues.jsonl),
  BD-025, BD-028, BD-040 and BD-024. BD-029 is unblocked and under independent review; the M0 critical path runs through it.

**Representative commits**

- [`1465499`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/1465499789059328b6476b9e5d3dd929f5b4182b) FrankenSim pinned at C
- [`b5feb18`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/b5feb18c691f041059e2a10faa1a1dc4a9e2161f) BD-023's verification record and receipt
- [`9df736d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9df736d240fb481fff5ea48e9ada6fe2e6b1ca1c) BD-025's receipt
- [`8e7e67f`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/8e7e67f7a2da49951773f7b633405fbcf3ab658a) BD-028's verification, records and receipt
- [`fceb72b`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/fceb72b0603ce9130c6782596f52dcd52b553300) BD-040's disposition; `[[target_override]]` in `forl-registry`
- [`cc40044`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/cc4004495cddfe767c88ba65528b417a63177d82) G-WS-01 counts only online rows
- [`0bd2afb`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/0bd2afb43f6c63269f6f438f4bae212e0f47452d) early-landed lints join G-WS-01
- [`e203fff`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/e203fff9d0e59dc8fe770cad633bcab8086d5131) `--only` for shared commands
- [`1054eef`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/1054eefd9372776cded3993f354242ff614d155f) BD-024's verification, GateRunRef and receipt
- [`5dc31ec`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/5dc31ec4f06dc0cfade85fa290ec2584f8e67c14) G-WS-01's first pass at WK0

---

## 51) The ICR and `forl-types` close on independent verification (BD-004, BD-029, 2026-12-03)

The same verifier method as in section 50 reached two more beads. BD-004, the 2011 Refinery ICR capture, closed. BD-029,
`forl-types` from the parallel stream and the next bead on the M0 critical path, was first found NOT CLOSABLE. Its gaps
were filled, and it closed.

**Delivered capability**

- **BD-004 closed.** The verifier tried to refute each criterion against the intake bytes:
  - it re-hashed all 268 distinct objects (1,532,331,700 bytes) and found no mismatch;
  - it rebuilt the 58-object source index from the archived page and the docket API records;
  - it re-tokenized all 211 CSVs (UTF-8, header order, sorted rows, number formats) and confirmed the two extractors
    agree on every table;
  - its re-run of the named check was byte-identical to the committed record.
- **The ICR check fails closed.** The verifier found that `icr_capture.py check` failed open: with no WK0-01 row it
  printed a 506 refusal and still exited 0 with `arm_00a: pass`. It now fails, and a regression test plants the
  missing row (the old code fails it). `registries/close_policy.toml` registers the check (`icr-archive`), because its
  record named a check string the archive route did not know.
- **BD-029's gaps.**
  - `GradeToken::parse` returns a typed `GradeTokenError`: code 112, subcase `grade_token_bare_name`, raiser
    `forl-types`, exit 3, and the offending text, with conversions into `IdError`, `Refusal` and `RefusalPayload`
    (P3R-R3 ruling 24).
  - `IdError` is `#[non_exhaustive]`, so a crate outside `forl-types` can no longer assemble a 511 by struct literal
    and slip past the refusal lint, as the verifier's plant did.
  - `crates/forl-types/tests/bd_029_golden.rs` pins the canonical bytes of all 93 codec types and enum variants, with a table digest
    computed independently. Run on both ISAs, it is the "golden codec vectors identical on both ISAs" check.
  - The same file runs 10⁴ seeded structure-aware mutations per type: no decoder panics, and all 20,607 accepted
    mutants are canonical.
  - BD-031's planted fixture now raises `forl-types`' 511, 902 and 505 subcases from `forl-store`, and each is
    reported.
- **BD-029 closed.** At `904aa20` the verifier found every criterion met on both ISAs: the six `bd_029*` targets
  pass on `mmax` (aarch64) and rch (x86-64), and the golden table's digest is identical on both. Three defects it
  planted in decoders were each caught by the fuzz. `scripts/e2e/bd_029_types_id.sh` runs the bead's seven
  end-to-end steps and passes on both ISAs; on x86-64 it checked that its golden digest is byte-identical to the
  aarch64 run's. BD-030 and BD-031 are now ready; the close-reason lint passes 19 closes with 0 findings.

**Closed workstreams**

- BD-004 and BD-029.

**Representative commits**

- [`9bb9f32`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9bb9f320519502034d8620abc001900ce19725b9) the ICR check fails closed; `icr-archive` registered
- [`e77f854`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/e77f854896e2514c110170325b855ccaf32b85af) BD-004's receipt
- [`904aa20`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/904aa206b3b8c75e169f2a2f62873a4b7bb2a403) BD-029's gaps: `GradeTokenError`, `IdError`, golden vectors, fuzz, plants
- [`d230ec4`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d230ec416966c0e97e15c0a5a1c8b3baf7aedfc6) `scripts/e2e/bd_029_types_id.sh`
- [`9b2f3a1`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9b2f3a1218600e0f079db0763dd0169a75647a32) BD-029's evidence on both ISAs
- [`2cd8b46`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/2cd8b4699d7e2657751f0f01cdf877d5176dea7e) BD-029's receipt

## 52) `forl-types`' time types close on independent verification, and main's two red tests turn green (BD-030, BD-031 and BD-032 partial, 2026-12-03)

BD-030 (`SimTimeNs`, `TimeAxis`, `QuadTemporalStamp`, `ClockDecl`, ADR-024) was written by the parallel stream. Its own
tests passed on both ISAs, yet the verifier method used for BD-029 found it NOT CLOSABLE. Its gaps were filled, and
it closed. A whole-workspace run on `mmax` at `491cda4` passed 1,541 tests and failed 2, both on main and both in
registry tests. This section fixes both.

**Delivered capability**

- **BD-030's gaps (`491cda4`).** The verifier found that the code met the bead's laws but the tests did not prove
  them:
  - The ±292.27-year range is now a property. `full_width_i64_arithmetic_is_checked_and_round_trips` runs 10⁴
    full-width and edge draws. Every instant and duration operation equals i64's checked arithmetic, and overflow
    refuses with 109 `sim_time_overflow`. 5,636 draws fit and 4,364 overflowed. Every instant round-trips its codec
    on both axes, and `the_range_is_plus_or_minus_292_27_years` checks the bound.
  - `Tick`, the retired name of `SimTimeNs`, survives only in `forl_types::RETIRED_TIME_ALIASES`. xtask's
    `bd_030_tombstone` lexes every Rust file in the workspace and fails on any `Tick` identifier. Strings and comments
    are not hits.
  - Compile-fail doctests cover a bare `UtcInstant` passed where `SimTimeNs` is expected, the reverse, and the reverse
    stamp direction. Each case pins its rustc error code, so a case that fails to compile for another reason no
    longer passes.
  - The collected-ordering laws get their own 10⁴ cases per axis with `collected` present: 1,249 accepted; 1,688
    refused because collected is before valid start, and 2,054 because available is before collected.
  - Every `TimeRefusal` is checked against its registered 109 row: code, exit, raiser, subcase and fix.
  - 29 golden stamp, clock and instant vectors are pinned. Their digest is `7d1fdc3b…1e3e` on both ISAs, and the
    verifier recomputed it independently.
  - `scripts/e2e/bd_030_types_time.sh` runs the bead's six steps.
- **The verifier's follow-ups (`76d7056`).** At `491cda4` the verifier found every implementation criterion met. It
  planted ten regressions in throwaway clones and nine were caught. The tenth, a `ClockPeriod::fixed` that accepted
  negatives, survived because `ClockDecl` re-checks the period. That plant, a wrong registered fix and an unpinned
  doctest are now caught, and the verifier's delta check at `9898121` re-planted all three.
- **BD-030 closed.** The close cites the verifier's records at `491cda4` on both ISAs and the e2e at `76d7056` on
  both ISAs. The x86 e2e ran from the canonical checkout, so its `sources.sha256` shows what it compiled. 58 of the 59
  hashed sources match `76d7056`. The generated refusal catalogue came from `572d8e8`, which only adds rows
  911/914/916. The verifier's delta check at `9898121` found BD-030 CLOSABLE. It also found four record flaws,
  none blocking, which are fixed in `39bfc19`. The receipt is ledger row 9 (`256f3ed`), and `xtask lint close-reasons`
  exits 0 at that commit on `mmax`: 20 closes, 0 findings.
- **Red test 1 (`2b6b26b`).** BD-027 registered `loc_budget`, but bd_032's round-trip test had no typed comparison
  for it. The test now compares `LocBudget`'s rows and passes 19/19.
- **Red test 2: BD-031 rows 116 and 941–944 (`9572684`).** `forl-tankage` raises 116 `segregation_violation` and
  `forl-clock` raises 944 `event_order_ambiguous`, and neither code had a row. So xtask's
  `live_tree_registration_is_clean` failed. §60.9 gives the code, key, class, exit and owner of 116 and 944, and of
  941–943, which share 944's plan row. All five are registered with those values. §60.9 names no remedies, so the
  fixes are marked provisional for the owner. bd_031 now passes 7/7, and the lint's unregistered-code findings drop
  from 4 to 0. 157 raiser findings remain, in 32 (code, raiser) groups. The BD-031 record asks the owner for six
  rulings on them. Most are M0 domain crates raising closure codes (101–103), 902 or 924 directly.

**Closed workstreams**

- BD-030.

**Representative commits**

- [`491cda4`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/491cda49d6947d3cf3768a5ceed4dbc7b0e456b3) BD-030's gaps: full-width range properties, `Tick` tombstone, pinned compile-fail codes, golden stamps, e2e
- [`76d7056`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/76d7056c08b16aa881cac0268141feaf4af07d23) the verifier's three follow-ups
- [`9898121`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9898121f0e2431b49907384e8ef1dfe80e4cf1b3) BD-030's evidence on both ISAs
- [`2b6b26b`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/2b6b26bb3f5e180fb17bd33cd88299347becc9ca) bd_032 covers `loc_budget`
- [`9572684`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9572684e14a7c98b5256604e14f114c9316bdc53) refusal rows 116 and 941–944
- [`39bfc19`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/39bfc1914c66acaeeff0e2f96c47594321c15809) the verifier's delta check (CLOSABLE) and its record fixes
- [`256f3ed`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/256f3ed7b7a575322fc29c0aab872965a41d5dd0) BD-030's receipt and close

## 53) `forl-ingest` exists: the ingest framework's first slice and the 3b holdout seal (BD-062 and BD-345 partial, 2026-12-03/04)

Every public-data family parser builds on `forl-ingest`: EIA-820/814, FRS, GHGRP, NEI, ICR, EDGAR, the Canadian
families and the assays. Before this section the crate did not exist. It now has the ingest framework's first slice
and the mechanism every parser bead must clear before authoring: the stratum-3b holdout seal. Both beads stay open.
Neither touches the network, and no real corpus has been sealed yet.

**Delivered capability**

- **Ingest framework, slice 1 (`24fe29e`).** The crate wires `forl-src`'s catalogue and use grants, `forl-store`'s
  CAS and journal, and `forl-claim`'s lanes and evidence classes into one path. Each failure has its own refusal
  (FE-06):
  - Identifiers are read from original text cells only. Spreadsheet corruption, such as `1.10041E+11`, a decimal
    point, digit grouping, a numeric cell or lost leading zeros, refuses 511.
  - Tables are schema-versioned UTF-8 RFC 4180 (`ParserId` name@version). Unknown, duplicated or missing required
    columns, ragged records and bad quoting refuse 902, with no fallback parser.
  - §49.6 vintages. `ReleaseEvidence` binds a release's availability to its payload digest, so June bytes under the
    April label refuse 510 `vintage_not_observed`. `VintageLedger` handles republication (the earliest evidenced
    release is kept) and correction. `as_known_at` admits only an `ObservedPayload` with `availability.latest ≤
    t_dec` that the `SelectionMode` admits. In FX-EDR-17 the archived 100 is read, the lag-reader's 80 refuses, and
    the exploratory read returns the 80, labelled and never gate-eligible.
  - FE-05 stamps carry vintage, `QuadTemporalStamp`, lane, evidence class and rights label on every observation.
  - Admission runs catalogue (508), fetch grant, terms (514), retain grant, then CAS. A `QuarantineCapture`
    retention goes to the quarantine store and stops there.

  `forl-src` re-exports the `forl-types` items its API uses, because §60.3 gives `forl-ingest` no `forl-types` edge.
  `bd_062` passes 16/16 on x86 (hz4) and aarch64 (`mmax`).
- **Stratum-3b holdout seal (`fbdc382`).** §49.8 step 3 needs each M0-core family's blind holdout sealed by digest
  before that family's parser is authored:
  - **Partitions.** `PartitionRule::SealedHash` withholds the lowest 20% of `BLAKE3(salt ‖ id)` order, rounded up.
    The salt is secret, and only its commitment is public. Using the commitment as the salt gives another partition
    (X2 finding 162). `PartitionRule::Listed` takes years, states or vintages.
  - **Sealing.** `seal` writes withheld payloads to a custody store, or a table's withheld records split byte for
    byte under the original header, and the rest to an authoring store. A probe blob refuses stores that share a
    CAS.
  - **Reads and gaps.** `AuthoringView` refuses and logs any read outside the committed authoring manifest (506):
    that log is the leakage probe. An unusable partition is a `StratumGap`, never waived.
  - **Counting.** A `SealRecord` counts only under `TwoIndependentTsa`: receipts from two different TSAs over its
    commitment, verified, and dated before authoring starts. `verify_unseal` reopens the salt, recomputes the
    partition and re-hashes custody.

  `bd_345` passes 13/13 on both ISAs.
- **Parallel stream (`d63934b`).** The two xtask clippy findings reported on BD-027 were cleared, and BD-053's
  `guard_bind` in `forl-basis` was hardened: it now checks provenance identity, prefix grammar and R-ST-4 at bind time.

**Still open.**

- **BD-062.** The network fetch, keys and mirrors; the 919 job budget, which `forl-runtime` raises at job
  submission and which is outside this crate's §60.3 row; the Tier-B scan; durable ledger records; `IngestSchedule`;
  and the evidence folder of BD-062.
- **BD-345.** The real seals and their two RFC 3161 receipts: BD-014's tool stamps only forecast registrations. For
  GHGRP, the 560 per-year tables take RY2022–2023 listed. Four all-year WK0-02 payloads (the summary-spreadsheet
  zip, the parent-company file, the data-sets page and the Subpart C unit-fuel zip) stay withheld whole until a
  year-split exists. Also open: custody that excludes authors at the OS level, the RFC 3161 port (BD-049), and
  the evidence folder of BD-345.

**Representative commits**

- [`24fe29e`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/24fe29eb02e1f7c976d4c9ac301e10945fe8be4a) `forl-ingest` slice 1: strict ids, schema tables, payload vintages, as-known reads, gated admission
- [`fbdc382`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/fbdc38266f75b2811b616eff7486dc21f1105a39) the stratum-3b holdout seal
- [`d63934b`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d63934b96dc61d29e068c689f948058ad64fe1c4) xtask clippy findings cleared; BD-053's `guard_bind` hardened (parallel stream)

---

## 54) World, optimizer, planner, gym contract and signer: ten days of code (2026-12-04 to 2026-12-14)

209 commits added about 74,000 lines under `crates/`, tests included. Only 17 of them name a bead, and nobody had checked the code against one. None of it is qualified, and
main did not compile at the end; section 55 says what became of that.

**What is there**

- **Optimizer and planner (`forl-opt`, `forl-plan`).** A refinery's planning question becomes a sparse linear problem with exact rational prices. A two-phase simplex solves
  small ones exactly, and a checker recomputes each answer from the original rows. On top of it: crude and cargo purchases, blends and pools, landing at the tide, and the highest
  bid at which a cargo still pays. It is a reference for small cases and no solver for a real refinery.
- **World and observations (`forl-world`, `forl-observe`).** Readings reach an agent when they are released and not before. The native world stops at the boundaries where somebody
  has to decide, wakes seats, and runs direct and standing orders on receiving, tanks and gas storage.
- **Gym contract (`forl-gym-contract`, first slice of BD-140).** How a policy is admitted, and the traits that a gym has to have.
- **Signer (`forl-signer`, development slice of BD-083).** Signs with development keys only, and only with a person at the terminal. Production keys are refused until the owner
  rules on custody.
- **Units and networks (`forl-unitops`, `forl-flowsheet`, `forl-assay`).** Hydrotreater catalyst that ages, air for the Claus furnace, amine wash, absorption and gas fractionation
  with their heat duties, and D86 and vacuum distillation curves turned into cuts.
- **Forecasts and archives (`scripts/forecast`, `forl-ingest`).** Editions of EIA's weekly and monthly reports, company imports and refinery capacity, with their revisions, and monthly
  forecasts for crude quality, runs, retail prices and RINs.

## 55) Main compiles again, and what the reality check of 2026-12-22 changed (RC-01, RC-02.1, RC-04, RC-08, RC-13.1, RC-15.1)

On 2026-12-22 the whole repository was measured at `63608f2` and compared with its plan. The record and the order of work that came out of it are in
`docs/delivery/bridge_plan.md`; its work items are the `RC` beads.

**Delivered capability**

- **Main compiles, and all its tests have run (RC-01, RC-02.1).** Three behavioural failures were wrong tests, each traced to the commit that
  brought it. Registries, contracts and refusal sites agree with the code again.
- **The owner's rulings of 2026-12-22 (RC-08, `docs/adr/ADR-030-wk0-owner-rulings.md`)** closed BD-031, the refusal registry, and BD-009, the CSB corpus.
- **README's examples are held by a check (RC-04).** `scripts/e2e/rc_04_readme_examples.sh` runs the 117 commands. They print the same bytes on x86-64
  Linux and aarch64 macOS, and a test holds the 336 numbers beside them.
- **`xtask lint commits RANGE` (RC-13.1)** names each commit without a bead. Of the 209 commits from 2026-12-04 up to `63608f2`, 192 named none.

## 56) A company season that agents can play: runner, port, planner, settlement, card and ceiling (RC-09, RC-10, RC-11, RC-31, RC-32, RC-27)

One made-up month of a small refinery runs behind the gym contract of BD-140. Plant, cargoes and prices are made up, and nothing is scored.

**Delivered capability**

- **`ProvisionalRunner` and one port for each seat (RC-09).** Mass, elements and energy close at every step. Snapshot, restore and a second run end in the
  digest of an uninterrupted one. A seat cannot reach a snapshot, a balance or a reading that was not delivered; examples that must not compile
  show it. `docs/delivery/gym_contract_map.md` maps the 69 public items of the contract to the world.
- **Plan, act, settle, compare (RC-10, RC-32).** A planner reads gauges, has each plan checked by an independent checker, and plays it. The month is settled
  in exact fractions, and the gap between plan and month is the exact sum of price, yield, volume, timing and quality.
- **Five casts on the same luck, and a card (RC-11).** One command plays 20 months with an idle, a scripted, a planning and a holding cast and with one simple
  rule, and says who did best and why. Over 400 months the planner is ahead of the holder by 173 cents a month, 166 to 179, once the luck of holding stock is
  out. It is not shown to beat the rule, which runs flat out on days when that pays and sells everything: -0.42 cents, -0.98 to 0.15 (RC-11.3).
- **A month in which planning pays (RC-11.4).** `weekly` as the last word plays a month whose product price has a weekly shape and in which no barge comes on 3
  days of 10. Both are told a week ahead. The bar is the best of 126 settings of a rule that waits for a better day. Over 400 fresh months the planner beats it
  by 3.70 cents a month, 3.12 to 4.27, which is 1.6% of what the rule earns. For that it had to learn to sell at noon and to expect ships that are late.
- **A proved ceiling for every month (RC-31).** No season of 2,000 exceeds it. The planner earned 76% of what idling left to earn, and the rule as much.
- **Any program can play the month (RC-13.4, first half).** `provisional_play` writes the readings of each wake as a line of JSON and reads commands. A seat that does not
  answer in time abstains, and the plant runs on. The commands of a season play it again to the same digest. A 20-line player in Python earned 56 cents in month 7, where the
  planner earns 53 and nobody can earn more than 71.
- **A season's digest covers what is still to come (RC-28).** Until 2026-12-25 two seasons whose next cargo or outage differed only in size opened with the same digest. The host
  works it out itself now. Digests of seasons changed with that, no amount did.
- **Five dishonest agents (RC-27).** One found a leak: a refused shipment told that a tank was empty. RC-27.1 closed it. The others are stopped, each by a named rule.

## 57) The exact accounts under attack (RC-17, RC-19, RC-30)

- **Can the tests fail? (RC-17)** Of 285 planted errors in `forl-balance`, `forl-stream` and `forl-tankage` that change a result, the tests of the time missed 64. Now
  they miss one. Three of the holes let the verifier accept a false proof that a mixture cannot exist.
- **680 years without a stop (RC-19).** A random operator played 320 years of the made-up plant and 320 of the bare one, and four casts played 40 more. Every balance closed
  after each of 5,956,800 hours. Two defects were found and fixed.
- **Rare stops on purpose (RC-30).** `provisional_splitting` estimates chances of a few in a million seasons, and is right on a case with a known answer. It needs 719 and
  200 times fewer steps than plain runs for two events, and only 9 times fewer for a third. A fourth was not reached.

## 58) Speed: from 58 to 144 refinery-years per core-hour, with the same exact amounts (RC-12, RC-18)

- **Measured first (RC-12).** A generated plant of the speed gate's size (180 components, 6 units at L1, 60 tanks) ran at 58 refinery-years per core-hour on
  an Apple M4 when the grid was first read. The gate asks for 300. Two cost models were rejected by the plant that they had not seen, and the report says so.
- **Then less work (RC-18.1 to RC-18.7).** Streams, tanks and constant inputs keep their digests, a season's past is digested once, a split has one digest for all its
  receipts, and splits and mixes do less. The same plant now runs at 144 with 14 units at L0 and at 89 with 31. An hour in month 12 costs no more than one
  in month 1. RC-18.4 and RC-18.6 changed digests on purpose; no amount changed.
- **A recycle works out only what changed (RC-34).** From one pass over a loop to the next, a unit whose inlets are the same to the last quantum keeps its result. When the loop
  has settled, every unit that was kept is asked once more, and one that answers otherwise stops the run (106). An hour of the refinery from crude took 35 s on a busy x86-64 host
  and takes 22; its day file is the same to the byte.

## 59) A twin of real plants (RC-33)

`docs/twin.md` gives each unit a level and says how far it misses. Level 3 means that the unit foretold a plant it was not set on, better than a copy does. The rule for each
comparison was written before the numbers were read, and most of the newer forecasts were posted before the plant's answers were opened.

- **At level 3:** the steam reformer's tubes, the catalytic reformer, the hydrotreater's bed, the amine units, the crude column, the stack of a hydrogen plant and an
  air cooler.
- **What did not hold is on record too.** The cracker's riser lost its level 3 when it was held against a copy. The forecasts for a residue hydrocracker, a gas turbine,
  a steam boiler, a steam condenser, two reformer columns, a vacuum tower and a whole refinery's yields missed their limits. So did those for the hydrogen in a coker's
  liquids, and for a cracker's conversion of hydrotreated feeds, the sulfur of its single liquids and its chimney.
- **From crude to products.** `crates/forl-flowsheet/examples/crude_refinery.rs` runs a real crude with a printed assay through crude tower, vacuum tower, coker,
  cracker, reformer, hydrotreater and hydrogen plant, with every element closed. The cracker's coke follows from its own heat, with one number that was fitted at one plant and
  held at a second. No plant has checked the whole (level 1).
- **A day to look at (RC-33.62).** `crates/forl-flowsheet/examples/crude_state.rs` writes 24 hours of that refinery into one file for a 3D scene, with both towers tray by tray
  and the cracker on dated runs of a real plant. `scripts/plant/check_state.py` closes every element, joule and tray from the file alone. What no source prints, such as a
  coke drum's cycle, is named there as unknown.
- **Heat from the products warms the crude (RC-33.63).** Between its tank and its heater the crude of that refinery now passes eleven exchangers and a desalter, and both heaters give 89 MW instead of 259.
  The law behind it was held against printed trains in Suez and South Africa and missed the crude's last temperature by 88 and 19 K, so it is level 1.
- **The crude tower has a size (RC-33.64).** The day file gives it 5.9 m of width, 40 m of height and 0.61 m between trays, copied from three towers whose builders or owners print theirs (level 1).
  A flooding law was tried first. As its rule was written it missed the real towers by a sixth to a quarter.
- **Refusals keep their code (RC-33.65).** A cracker asked to burn outside its card's CO/CO2 or O2 range now refuses with 106 instead of calling the card faulty. A flash inside a search for a temperature passes on the code of
  what refused below it, and an extent that would leave less than nothing says 105 for molecules as for lumps. The reformer's severity card reports the hydrogen that it makes, where a second formula contradicted it.
- **The heaters burn fuel (RC-33.66).** Both day files say what each heater of the reformer, and in the refinery from crude those of both towers, burns, how much air it takes and what goes up its stack. The reformer's
  outlet now warms its feed. Held against ten stack tests in Detroit, FORL's crude unit burns 94 in 100 too much for a barrel and its reformer 30 too little, where 15 were allowed, so it is level 1.
- **A gas plant, stage by stage (RC-33.67).** A drum and four towers part a cracker's gas and raw gasoline into dry gas, LPG and gasoline, with 13 more gases and with oils as cuts of their boiling curve. A stamped forecast for a plant in China
  misses its temperatures by 24 K where 5 were allowed, and holds on its four products (1.5 t/h of 154, 3.1 allowed): level 1. One solver now runs every column of this kind. The four judged columns give the same numbers on it, and the older solver is gone.
- **The refinery from crude has a gas plant (RC-33.68).** The gas of its cracker and its coker no longer leaves as it came: that plant parts it, with the cracked gasoline, into 21.8 t/h of dry gas, 50.6 of LPG and 97.5 of gasoline.
  The day file holds all 67 stages of its four towers. The towers are the Chinese plant's and the oils boil like an American one's, so it stays at level 1. A second calculation without FORL's code agrees, and no older number of the day moved.
- **The gas plant's columns against a second plant (RC-33.69).** A stamped forecast for ENAP's refinery at Bío Bío in Chile holds on the design (seven temperatures within 2.2 K, two recycles within 8.1 in 100) and on four temperatures of a measured day (4.0 K, 5 allowed).
  It fails on that day's fuel gas, 15.5 in 100 too much where 5 were allowed, so the gas plant stays at level 1. A column's reboiler can now be set by its temperature, and a row that runs dry on the way to a solution is refused with 106 instead of without a code.
- **The refinery from crude burns its own gas (RC-33.70).** Its dry gas is washed with amine down to 3.8 ppm of hydrogen sulfide, where the law in the United States allows 162, and burns with two more of its gases in nine heaters. Those of the coker, the hydrotreater and the cracker's feed are new.
  In the usual hour they take 58 in 100 of it. Boilers burn the rest, and with the cracker's hot flue gas and the hydrogen plant's furnace they raise 220 t/h of steam, 99 more than the refinery uses. Chimneys are measured ones from Detroit and the steam is Trecate's. A second calculation without FORL's code agrees over all 24 hours.
  No refinery was found yet that prints its gas, its fires and its steam together, so this is level 1.
- **A design house beside FORL's heaters and Detroit's (RC-33.71).** After a stamped forecast five cells of the report on ReCAP's reference refineries were opened: the fuel of five units for a tonne of feed, from Amec Foster Wheeler's own database. They are no measurement, so no level moves.
  FORL misses four of them by 30.5 in 100 where 25 were allowed, a copy of Detroit by 48.8 and one of Taranto by 31.3. The design house's crude unit burns 1.26 times as much as FORL's and 2.4 times as much as Detroit's, so for crude it is Detroit that stands alone. FORL's reformer burns too little by every source. The coker's cell is 0.000 and was left out.
- **FORL treats its naphtha before the reformer (RC-33.72, docs/twin.md).** Exchanger, charge heater, bed, drum, and a stripper with a fired reboiler, on FrankenSim's equation of state and with two more fires on the refinery's own gas. The heat of both heaters was foretold and stamped before the printed heats were read.
  The charge heater holds: 1.0 in 100 from Kaduna's design, 7.9 and 19.4 below two tests in Detroit. The stripper's heater fails: 28 in 100 below Kaduna's where 15 were allowed, and twice and three times what Detroit's burned. Over Detroit's four tests the miss is 117 in 100 where 25 were allowed, so the unit stands at level 1.
  More reflux explains five eighths of the miss at Kaduna. FORL's number for its condensers was stamped before they were read. The bed removes nothing yet, because FORL's naphtha holds no sulfur.
- **FORL's steam turns a turbine before it heats (RC-33.73, docs/twin.md).** Three steam mains and one turbine with two taps and a condenser stand where all steam came straight from the boilers. FrankenSim's steam tables give the ideal fall, a published line of power over flow what a machine makes of it. In the usual hour that is 28.4 MW, and 74.3 t/h go to the condenser. The reboilers now take steam from the lowest main that is warm enough.
  The power of four real machines was foretold and stamped before it was read. The law hits two, by 0.9 in 100 in Taranto and 7.7 in a sugar mill in Brazil, and foretells about twice too much for the other two. One share of the ideal power for all does better, so the turbine stands at level 1.
- **Machines move FORL's gas (RC-33.74, docs/twin.md).** Eight of them, from the cracker's air blower to the hydrogen of the naphtha's hydrotreater, on FrankenSim's equation of state and with one published efficiency for pistons and one for turbo machines. In the usual hour they need 13.3 MW, and the steam's turbine gives 28.4. No stream of the refinery changes by them.
  The power of two real hydrogen compressors was foretold and stamped before it was read. FORL asks for 16 in 100 more than their maker over his table and for 14 more over three suction pressures, where 10 were allowed, so the machines stand at level 1. The turbine's law failed on a fifth machine, as the forecast said it would.
- **Pumps lift FORL's liquids (RC-33.75, docs/twin.md).** Fourteen of them with their motors, from the crude to the cooling water. Their efficiencies are the least that two European laws allow new ones. In the usual hour they need 1.96 MW, and with the machines for gas they leave 13.2 of the 28.4 MW that the steam's turbine gives. No stream of the refinery changes by them.
  Four judges were foretold and stamped before they were read. For 17 pumps of Zambia's waterworks FORL misses the best efficiency by 6.6 points where 5 were allowed, and one flat number of the US Department of Energy by 7.5. FORL foretells 14 to 51 in 100 less power than the meters there show. The loads of 23 designed power plants fail by 18 in 100 where 10 were allowed. A feed pump with seven stages in Italy holds. So the pumps stand at level 1.
- **Eight pumps at FORL's two towers, and pumps of a refinery as judges (RC-33.77, docs/twin.md).** They lift the reflux, the pumparounds, the naphtha and the kerosene, and need 0.84 MW. Fifteen pumps of a crude and vacuum unit designed for Taranto were foretold and stamped before their list of powers was read. FORL misses them by 31 in 100 where 15 were allowed and their sum by 17 where 10 were allowed, so the pumps stay at level 1.
- **One cooling tower takes the refinery's waste heat (RC-33.78, docs/twin.md).** It is 343 to 402 MW, and before only two places had water for it. The tower stands in the air that Detroit's airport measured on 4 February 2019, loses the water that evaporates, and its fans turn as fast as the hour asks. The cooling water's pump grows from 0.4 to 2.8 MW in the usual hour, the fans take 0.5 to 1.4, and in two hours of the day the refinery has to buy electricity.
  What fans take was foretold and stamped before it was read. The law, the least that an energy code asks of a new fan and the cube of its speed, failed: by 123 in 100 beside 23 measured states of a pilot plant where 20 were allowed, sixfold beside 21 designed power plants, and by 76 in 100 beside a unit designed for Taranto. The refinery's fans go by the designers' share and the pilot's meter instead, at level 1.
- **A cooling tower that draws its own air (RC-33.79, docs/twin.md).** Nobody tells FORL the flow of air: it is the one at which the pull of the warm damp air equals the resistance of a high shell. The refinery's own tower keeps its fans.
  Set on the designers' formula, the tower foretold two years of two great towers in Opole before they were read. It hits the temperature of the cooled water within 0.62 K, but their lost water comes out 29 in 100 too high in calm air where 10 were allowed, and 20 over all classes where 15 were. It is no better than the simple balance of the towers' own authors, and stands at level 1.
- **Nothing for free: the refinery's heat closes (RC-33.89, docs/twin.md).** FORL's books said how much heat a unit takes up and never asked who gives it. In the first hour of the refinery's day 16.7 MW came from nowhere, and 5.1 MW of the pumps' work ended nowhere. Now a deaerator warms the boilers' water, hot products warm two feeds and a gas, and coils in two heaters superheat steam. In each of the 24 hours what comes in and what leaves differ by at most 14 W while 353 to 434 MW burn. A second calculation finds every line of the balance, and the duties of ten reboilers and condensers.
  It costs power: 25.9 MW from the turbine in the usual hour instead of 28.4, 5.6 MW left on average over the day instead of 6.4, and five hours instead of two in which electricity has to be bought. Three kinds of heat still have no other end, at most 0.1 in 100 of what burns each, and the state file names them. The balance proves givers and takers and no amounts. No plant judged it, and no level rises.
- **A boiler's pressure moves (RC-33.86, docs/twin.md).** Water, steam and steel of a boiler share one temperature, and FORL now follows it in steps of seconds when the fire, the feed water or the valve moves. Five runs of a 160 MW power station were foretold and stamped before their pressure was read. When the fire moves, FORL misses by 9.4 in 100 of the pressure's movement at low load and by 31.6 at high load, where 25 were allowed. Three simple guesses miss by 61 and more. The answer to feed water misses by 84 where 60 were allowed. Level 3.
- **The water in a boiler's drum (RC-33.88, docs/twin.md): the forecast failed.** Steam under the water lifts it, so the level rises with the fire and sinks when the fire goes out. The law that was foretold and stamped for four runs of the same power station missed all five judgments, by 53 to 106 in 100 of the level's movement, and is not in FORL. The published law of Åström and Bell (Lund, 1998) stands there instead and misses by 26 to 73 in 100. Its authors knew these records. Level 1.
  The refinery's steam main, when its boilers lose their fire, loses a tenth of its pressure in 5 to 22 s. That depends on how much water and steel the boilers hold, which nobody printed, so their size is borrowed from the power station.
- **The refinery is a library, and `forl` runs it (RC-57, RC-58).** The refinery from crude stood in example programs that tests and other examples took in by path. It now
  is the crate `forl-archetype`, and its day and its year of weather are the same bytes as before. The first `forl` command asks it for an hour, its chimneys, every unit, a day
  or a year, and says of each refusal code what helps. The chimneys are the first use of `forl-emissions` outside examples and tests. The push gate's clippy and tests now read
  code behind a feature that switches on a crate; before, nothing would have judged it. The old files pass the crate on, so nothing that took them in had to change.
- **What a heavy crude is worth here (RC-61, docs/twin.md).** `forl refinery crude` says what a barrel of Merey may cost beside one of Leona, year by year at the prices that American refiners got from 1983 to March 2022: 2.52 dollars less on average. It is the second slice for scenario NS-01, beside the parcel in a month's plan (RC-47).
  Whether the market pays like that was foretold for 466 months and stamped before the prices of the heavier class were opened. It failed on all three counts. The heavier class was 0.38 dollars dearer on average, and dearer on average in every year from 2010 on.
- **Which setting earns the most (RC-66, docs/twin.md).** `forl refinery best` runs eight settings of the crude tower and sells their products at the real prices of 1983 to March 2022. The one with the most kerosene wins 465 of 466 months, by 0.24 dollars a
  barrel on average and 0.67 in 2008. That is too simple: nothing looks at the products' quality yet, and a real refinery draws no more kerosene than may stay liquid in a cold aeroplane (RC-36). A setting that a law of the plant refuses is named with its code.
- **A real table can be sealed (RC-20.1).** `seal_records` withholds a fifth of a table's samples, drawn by their hashes, before anyone writes its reader, and `scripts/holdout/seal_ledger.py` chains the public records and has them stamped.
  So a comparison with real crudes will have samples that nobody's code has seen. Tried on a made-up table with seven planted cheats, all refused. No real table is sealed yet.
- **The refinery makes sulfur (RC-60, docs/twin.md).** The hydrogen sulfide that both amine circuits wash out used to leave the refinery as it was, 2.2 t/h. Now a furnace, two beds and three condensers make 2.0 t/h of liquid sulfur and 4.6 t/h of steam of it, and what is left is burnt. No conversion is put in: FORL finds what 24 gases become from their free energies.
  A second calculation agrees. Beside a refinery's plant in the Middle East the first bed is 2 °C too cold and the furnace 59. That comparison was not blind, and its stamped version missed the furnace by one degree more than was allowed. With the new steam the refinery buys electricity in three hours of its day instead of five. Its chimneys send out 437 kg/h of sulfur dioxide, 124 of it from the new plant, which has no unit for its tail gas. Level 2.
- **A unit cleans the sulfur plant's tail gas (RC-68, docs/twin.md).** The plant's two beds leave 3 in 100 of the sulfur, and 124 kg/h of sulfur dioxide went up its chimney. Now a third bed turns that back into hydrogen sulfide, water cools the gas, and a small
  amine circuit sends the hydrogen sulfide to the furnace again: 99.98 in 100 become sulfur, and 0.9 kg/h leave. Held blind against units that EPA had tested, it is near on two counts, where FORL's own range is too wide to prove much, and 11 times too low on
  carbonyl sulfide. Level 1.
- **Who gives up steam when the boilers trip (RC-70, docs/twin.md).** `forl refinery trip` puts out the boilers' fire in any hour of the refinery and says second by second who stops. In the usual hour 42.9 of 57.1 kg/s of steam are gone.
  The hydrogen plant stops after 30 seconds unless the turbine's condenser, the reformate's columns, the gas plant and the crude towers all let go of their steam before. The boilers' size is borrowed from a power station and the order is FORL's own, so this is level 1.
- **An amine plant that moves (RC-33.90, docs/twin.md): the forecast failed.** Absorber, stripper, exchanger, sumps and pipes stand in one loop with monoethanolamine and remember what is in them, so FORL can follow the CO₂ minute by minute. The CO₂ plant beside the refinery at Mongstad was foretold in nine settings and three tests and stamped before its answers were read. When the gas changes, FORL misses the CO₂ driven out by 81 and 62 in 100 of its movement where 40 were allowed, and one stirred tank does better. When the solvent falls, FORL misses by 26 and beats every guess. At rest it misses by 3.2 in 100, but the same heat for each kilogram misses by 2.1. Level 2. Monoethanolamine is new among the solvents, fitted to laboratories' pressures and heats.
- **How thick the oils run (RC-33.85, docs/twin.md).** The state of the refinery now tells the viscosity of the diesel, the gas oils and the residues that leave both crude towers, at 60 and 98.9 °C, with the two ends between which each must lie. It says nothing where too much of an oil was never measured. A second calculation agrees.
  The rule for mixtures was foretold for two papers and stamped before their numbers were read. It missed 19 measured mixtures of diesel and kerosene by 13.8 in 100 where 3 were allowed, and their densities and those of 40 thinned residues by 2.0 and 4.6 kg/m³ where 1 and 2 were. The 48 viscosities of the second paper agree within 0.25 in 100, but they turned out to be the authors' own calculation with the same rule. Level 1.
- **The refinery takes another crude (RC-33.84, docs/twin.md).** Leona's page prints a second assay, Merey, heavier and with twice the sulfur. The refinery that was built for Leona now runs on any mixture of the two, 0 to 36 in 100 Merey in the usual hour. More residue and coke, less naphtha, diesel and hydrogen, and the reformer has to run up to 7.7 K colder. Then FORL has no measurement for so little oil over the hydrotreater's bed and refuses. That is an end of FORL's law and not of a plant. A second calculation agrees. Level 1. A day takes 1.15 times as long as before where the rule allowed 1.1, because the loops of nine of its 24 hours go round in circles of whole micromoles before they settle.
  Whether crudes distill as their parts say was foretold for twelve measured blends and stamped before they were read. It failed: yields are missed by 1.8 wt% where 0.9 was allowed and densities by 0.018 g/cm³ where 0.002, and equal parts do as well as the true shares. Three of the twelve samples seem to hold hardly any of the crude on their label, but the rule fails without them too. Level 1.
  Both gas recycles now follow the oil of every hour, so 23 hours of Leona's day move a little. A light column whose whole distillate leaves as vapor is no longer refused when rounding goes against it.
- **A loop of propane for what water cannot cool (RC-33.83, docs/twin.md).** Two places in FORL's refinery stand at 10 and 12 °C, and nobody took their heat. Now propane does, 1.94 MW with 447 kW of electricity in the usual hour and 982 in the warmest of 2019, and the cooling tower gets its heat. The compressor's law was foretold for two measured heat pumps, within 5.4 and 13.0 in 100 (15 allowed), and for thirteen machines of a maker's list, missed by 23.8 (10). Three simpler guesses do better on the list. Level 1.
- **The refinery's own condenser, and a year of weather (RC-33.82, docs/twin.md).** Behind the refinery's turbine stood a fixed 0.05 bar. Now there are 888 tubes a pass, and the pressure follows from the steam and from what the cooling tower makes of the weather: 3.98 to 7.93 kPa over the day of the state file. The new example `weather_year` runs every hour of 2019 in Detroit's air. Warm water costs 1.40 GWh, and the warmest hour 0.93 of the last part's 10.53 MW. The condenser's law was foretold for a third plant, Qinshan. Its coefficient is hit within 11.6 in 100 (15 allowed), the pressure missed by 0.205 kPa (0.2), and a guess that knows the design does better. Level 2 stays.
- **What warm water costs a turbine (RC-33.81, docs/twin.md).** Condenser and turbine together against 1,382 hours of a real 200 MW unit, a January and a July, read from a paper's own charts. Of six forecasts one held. Set on January, FORL misses July's steam by 1.18 K where 0.8 were allowed and says that warm water costs 6.1 MW where it cost 4.2. No level moves. Two of the plant's heat meters are 9 in 100 apart in January, and the rule had mixed them.
- **The condenser of a real power plant (RC-33.80, docs/twin.md).** `Condenser` is told what its bundle keeps of the film, by a laboratory's law or by twelve condensers in service, and can find the temperature of its steam by itself. Five loads of a Polish 200 MW unit were foretold and stamped before they were read, and hit within 0.16 kPa. New tubes at Humboldt Bay were missed by 11 and 28 in 100 where 10 were allowed. The steam condenser rises from level 0 to level 2.
- **No check of the twin takes a NaN for a small gap (RC-33.76).** Every comparison with a NaN is false. So 48 of the scripts that calculate the twin's numbers a second time would have accepted one in their own table. A tool now plants a NaN in the first and the last number of every such table, and every script refuses it. A Rust test looks for one in all tables before each push. None was there, and mending the scripts moves no number. One script made a NaN itself, by dividing 0 by 0 where both numbers agree.
- **The refinery's day is the same bytes on Linux and on a Mac (RC-33.76).** 27 of its 297,288 numbers used to differ in the last digit, by at most 2.5 parts in 10^15. Three examples and six test files that examples share took powers, logarithms and cube roots from the platform's own library. They take FrankenSim's now, and a Rust test keeps it so.
- **The same numbers in half the time (RC-33.61).** The columns for light hydrocarbons settle in far fewer rounds. No printed number of the refinery moved by more than 6 parts in 10^12.

## 60) The first forecasts are scored (RC-05, RC-06, `docs/forecast/round_1_results.md`)

Eleven of the fourteen forecasts registered on 2026-11-30 resolved on EIA's weekly report of 2026-12-16. The forecast beat its seasonal baseline on 6 and
simple persistence on 2. One week is one observation, so this shows no skill either way.

## 61) The runtime's contract, and the records of where the project stands (BD-033, RC-13.2, RC-13.3, RC-14, RC-15, RC-16)

- **`forl-runtime` keeps what it promises (BD-033).** A job's wall limit and region are enforced, a job gets only the capabilities it declares, and leaves no task behind.
  The laboratory runs 1,000 seeds, and a stopped job says why.
- **The open plant beads against their tests (RC-13.2).** Of the 1,120 criteria of 145 open beads 113 were met and 186 in part. For many of these one small test was
  missing. 71 new ones bring it to 162. Two criteria turned out to ask for what the code cannot do: BD-055's threshold of 0.10, and a code for the error of the basis map (BD-052).
- **The world and planning beads (RC-13.3).** 14 of their open criteria are met and 53 in part. `scripts/beads/criterion_tables.py` checks both tables in `evidence/` against the
  tracker, the source and a test run, and 80 open beads carry the label `slice:landed` with a comment that says how much of them has landed. The world has no scheduler, checkpoint or
  wake book beside the clock's and the runner's. What it does have twice is the round in which every seat that woke answers (RC-13.4).
- **`registries/goals.toml` (RC-14)** names the beads and gates behind each of the plan's 60 goals, scenarios, bets and anti-goals, and `xtask lint goals` works out how
  far each has come. README prints the table (RC-15).
- **`xtask lint wip --stall` (RC-16)** says whether bet BET-18 has fallen, from the tracker alone. It had, on 2026-12-18, and nobody had noticed. The owner's ruling on the paper
  `docs/adr/DRAFT-bet-18-stall.md` is open.

## 62) The website (franken-refining.com, `web/`)

The site runs the crates of this repository in the browser as WebAssembly. Its 3D plant, its process scenes and their physics are described in `web/TWIN.md`.

## 63) A gate before every push (RC-03.1)

`main` did not compile for 14 commits on 2026-12-01 and again for 16 days until 2026-12-22, while every check looked at somebody's working tree.

- **`scripts/gate/prepush.sh COMMIT` says whether a commit may be pushed.** It brings the commit to a build host. There `xtask prepush`, built from `origin/main`,
  checks it out in a clone of its own and runs format, clippy over every target, the lints, and the tests of the changed crates and of all that depend on them. Without a host
  it says `unverified`; it never builds on the caller's machine.
- **What is red may only shrink.** `xtask/push_gate.toml` names each unformatted file and each red lint with its count. Raising one takes a row of the owner that is already on `main`,
  and an accepted ADR has to name that row.
- **A lint is not switched off in passing.** The workspace's lint table may only get stricter, `clippy.toml` and its like change only with the owner's row, and an attribute that lets
  a clippy lint pass names that one lint and says why. The other session found both gaps when it read the gate.
- **A test cannot vanish.** One that ran on `main` and does not run in the commit is a finding, unless the message names the test that takes its place.
- **A commit that changes the gate has to prove its own.** Twelve faults are planted into it one after another, at least one for each step, and its gate has to refuse each. It also has to
  pass its own commit, since one that refuses everything would notice every fault.
- **`scripts/gate/nightly.py FOLDER` runs the rest once a night (RC-03.2):** every test program and doc test, every Python suite, the plant's reference tables worked out again in
  Python, a day of the refinery from crude, all lints, README's commands and numbers, and the stall check. It names what is red, what changed since the last night with the commits in between, every commit that reached `main` without a receipt, and what the owner's records
  gained. It stays inside its core-hours and sends nothing anywhere.
- **What an hour costs cannot creep up (RC-18).** A test holds the digests and the hashed bytes of 20 hours, for three sizes of plant, new and after a year of releases, against a
  table whose every row says why it is that much. The nightly run times the same hours, and one that takes more than a tenth longer than the best on that host is red.
- **A close no longer waits for the disk.** To find who reads a changed file, the gate looks for its folder's name in the crates. It took prose that ends in "evidence" for the folder
  `evidence/`, so every closed bead ran the store's tests again, 10,000 disk syncs among them: about twelve minutes. Now the name has to stand alone or end a path.
- Eight Python suites that failed on a clean clone are mended: three needed a folder that only Linux has, one took its example from a list that had become empty, one was too
  impatient on a busy host, and two failed where the operator's archive is absent and now skip those five tests by name. The gate register named the plan as it stood before
  ADR-030.
- Three more suites, those of the EIA's import figures, never ran a test when they were called. They do now, and all 25 pass. A suite that does not say how many tests it ran
  counts as red.
- **Test builds optimise the hashing crate, `fs-blake3`, and nothing else more than before.** The four longest test programs need a fifth less computing with it. All checks
  stay on.
- `forl-signer` was the one crate that did not take the workspace's lint table. It does now, and the gate asks it of every crate.

## 64) What crosses a process boundary (BD-045)

- **`forl-wire` holds the frames that its bead asks for.** The request names its operation, arguments, inputs, locks and budget. The reply holds the receipt of the run, and
  `CheckedReceipt::answers` says whether it answers that request. `forl.receipt.v1` has all fields of §62.6, with the lane, the uses that a receipt may be cited for, the claim of
  determinism and the gate runs. Before, most of them were missing or free text, and a refusal named neither the frame nor the field.
- **A refusal says what the receiver has.** A receiver that refuses for another stack lock, catalogue or worker generation (901, 915, 904) writes its own into the reply, and
  the caller learns it from there. A code or subcase that nobody can raise does not read, and a job that did not complete has no output.
- **One value has one spelling.** 26 golden frames stand in `tests/fixtures/bd_045/goldens.tsv`. `scripts/e2e/bd_045_wire_golden.sh` compares them between the architectures
  and feeds frames with one planted fault each to a real program, which has to refuse each under its registered code and name the field.
- **The nine receipts of week 0 are superseded, not edited.** None validates, because a compile job wrote `null` for its catalogue, calendars and case.
  `evidence/BD-045/superseding_receipts.jsonl` holds a new receipt for each, which cites the old one's digest and lists what it lacks.
- **`forl-signer` no longer fills its receipts with stand-ins.** Its lock and catalogue digests were digests of a constant text, and without
  `FORL_SOURCE_COMMIT` it wrote the null commit. Now the digests are those of `Cargo.lock` and `rust-toolchain.toml` at build time, what it does not have it declares as none,
  it claims no determinism, and without a commit it mints nothing (exit 2).
- `xtask check-budget-parity` stands in the roster of `xtask lint all`, which runs it from phase M0 on. Until then the test `bd_045_parity` checks the two crates.
- **The contract lists the fields of every frame.** The first reader who wrote the frames a second time had to look into the tests for them. All 26 golden frames came out
  equal in that second writing, in Python (`evidence/BD-045/second_reader/`).

## 65) Nothing depends on the signer, and a person sees what they sign (BD-083)

- **`xtask check-deps` has the rule that the signer's bead relied on.** Whoever names `forl-signer` as a normal or build dependency is a finding (`INV-SEC-01/signer`): renamed,
  optional, behind a feature or for one platform. All features are on for this, so it sees a helper crate that only a feature brings in.
- **The person at the terminal sees all that will be signed before the challenge:** kind, id, role, scope, class, subject, both times as dates and the signing key. Before, they saw a role.
  The signing function takes only what was shown and confirmed, and no other key than the one that was shown.
- **What may be signed is one check,** and reading an artifact makes the same one: each kind has its own fields and its longest life, texts are plain, and nothing is durable. An artifact of a
  stranger's key that said `Durable` had verified.
- **The authority log is written before the files,** so no artifact exists that a given log does not know of. If a file then cannot be written, the log says that too.
- **Nothing that is there is written over,** be it a key or anything else, and two flags cannot name one file.
- **The signer says no to what it does not understand.** Each command has its own flags. An unknown one, one that stands twice or a missing time ends with exit 2 before anybody is asked
  for anything. Before, a key without `--issued` was signed with a made-up time.
- **Its receipt covers what was asked for:** its digest is that of the operation and of all the flags that say what is wanted, and the inputs name the signing key.
- Of 195 one-line faults planted in the signer, its tests had missed 81; now they miss none that changes what it does. `scripts/e2e/bd_083_signer_custody.sh` does what the bead lists; it
  had reported steps that it never ran. The other session read the repaired draft and found eight more holes, which are mended here.

## 66) An agent runs the refinery from crude for a month (RC-34)

- **Two finished halves are joined.** The runner behind the gym contract had one made-up plant with six units, and the refinery built from real plants' records could only be printed. Now
  `refinery_month` puts that refinery between a crude tank and seven product tanks. A manager reads tanks and prices each morning, sets how much kerosene, diesel and gas oil the crude
  tower gives, and sells.
- **Every hour is the network's own,** from the crude to the products, with the refinery's own fuel gas and its steam. It is settled once for each setting and audited as one unit: in each
  month that was played no atom and no joule was missing.
- **The models say how far one may go.** Beyond its range the hydrotreater refuses, and the manager reads which variable went where. Asking what a setting would make costs nothing.
- **Any program can play it** over two pipes: `try`, `run`, `sell`, `done`.
- Ships, tanks, prices and the jetty are invented, no product's quality is looked at, and no plant has checked the whole (level 1).

## 67) A planner for that month, and a proof of what nobody could have passed (RC-35)

- **The exact planner runs the refinery.** Every morning `forl-opt` solves the next ten days of running and selling in exact fractions, and the manager does today's part. It knows no price
  and no ship ahead. Over 100 fresh months it earns 20.18 million made-up dollars a month, 0.75 [0.68, 0.83] million more than the best simple manager.
- **Every played month gets a ceiling** (`most_usd`): what nobody could have earned with those settings, whatever they knew. The proof is a set of multipliers, checked together with the month
  that was played, row by row. Players who throw dice looked for a month that the proof has no place for and found none.
- So an agent's result can be read now: the planner reaches 87% of the ceiling and the best simple manager 84%. The same planner, told every price and ship
  ahead, reaches 97.7%, so the ceiling is close as a rule. In 6 of the 100 months it is loose, when crude was dear and a ton of it left little.
- The ceiling speaks about the settings of the menu and those that the player ran, and about no other.

## 68) A month that hides something (RC-37)

- **The month can keep a secret.** `refinery_month sealed` draws the hydrotreater's catalyst from the nine that Bandar Abbas's printed runs imply, 0.75 to 1.46 times as active as the one in FORL's
  book, and tells nobody. The new crate `forl-truth` seals it by types: sealed, it can be neither printed nor copied, because such a program does not
  compile, and a read without the reader's credential is refused with 314. Whoever holds the credential can do with it what they like. In the month only the runner asks, so that refusal is met in the crate's own tests alone. The seal keeps FORL's
  crates honest among themselves. A program in the same process that sets out to read the memory is not kept out; a player behind two pipes is.
- **It matters because diesel now has a limit.** With more than 2,000 ppm of sulfur (Directive 93/12/EEC) it is sold as heavy oil. A manager can run the hydrotreater hotter or colder, and heat
  wears the catalyst out.
- **What it is worth to look.** A forecast was stamped before a hundred sealed months were played, and its three lines held: a planner that learns the catalyst from the lab earns 4.38 million made-up
  dollars a month more than one that believes the book, and 0.16 less than one that is told. But a plain rule does as well as the planner that learns: 9 K hotter after a bad diesel, 3 K
  colder after one with much less sulfur than allowed, and no move after a refusal that left a good one (+0.001 million a month between them, 95% interval -0.005 to +0.007). That rule was
  made after the first hundred, with the nine catalysts known (`evidence/RC-37`). An independent reader then searched for the best rule of this kind. It goes 8 K up and 4 K down, and
  over the same hundred months it earns 15,000 dollars a month more than the planner that learns [7,000, 23,000].
- A player over two pipes gets a commitment before the month and the secret after it, and can check that both belong together.

---

## 69) Enter a program of your own (RC-38)

- **A result with its error.** `refinery_month enter MONTHS DAYS -- PROGRAM` lets any program play a set of months at the refinery and says how many dollars a month more or less than FORL's planner
  it earned, with a 95% interval and the least difference that so many months would have shown. If the months cannot tell, it says so.
- The months, the rival and what FORL's own managers earned are fixed in the battery's name before the program plays. The secret behind the months is told at the end, so that another program can
  play the same ones. `refinery_month sealed enter` does all of it with hidden catalysts.

## 70) The month is closed (RC-39)

- **Why the month earned something else than planned.** `refinery_month closes` plays each month twice: as the first morning let the planner expect it, and as it came. One line says what was planned,
  what was earned, and how much of the difference prices, yields, amounts and days made, each with its range over all orders in which these four can be counted. The wear of the catalyst stands beside them.
- `refinery_month sealed closes` does it with a hidden catalyst. Then the diesel that was no good stands under the yields. With `books` as the last word the program also prints the trades and runs, so
  that anybody can split the difference again.

## 71) The month in a browser (RC-40)

- **franken-refining.com plays the month.** The page runs `refinery_month` itself. A visitor sets the crude tower and says what is sold on which day, reads what the planner earned and what of the
  money was luck, and lets the browser prove the ceiling again.
- **The month fits into a browser.** `refinery_month` compiles to WebAssembly and plays there from kept hours, so nothing of the refinery has to be settled first.
- **Settled hours can be kept.** `refinery_month keep` writes them as a text, and `refinery_month --hours FILE` begins from it without settling any. The text ends with its own digest, so a changed
  character is found.
- `refinery_month play MONTH DAYS alone` leaves out the other managers and the ceiling.

## 72) What was luck (RC-41)

- **Luck has a column.** Each month's line now says how much of the money came from prices that moved while products stood in the tanks: what the maker of the prices expected of it, and the rest, which
  nobody could know.
- **Whoever uses prices ahead freely is named.** `refinery_month enter` compares everybody's luck with what chance can give, and that bar holds for a player that watches its own luck too. FORL's
  own cheating manager plays every set, so each one shows whether the alarm works. A player that hides what it knows can stay below it: the contract says how much that is worth.

## 73) The month's books (RC-42)

- **A refinery's month can be closed like a ledger.** The new crate `forl-ledger` journals each movement of oil once, in whole femtograms and whole cents. A movement that
  is sent twice stands there once, and an entry can be taken back but not removed.
- `refinery_month books` makes the books from the ships, runs and sales alone. Every tank closes to exactly what it holds, and the money to a cent for each priced
  movement and twelve more. A sale that nobody booked shows as oil missing from its tank.
- An independent reader found the first draft wrong in one promise: entries taken back in another order than they came could leave a cent between two causes. Such a cent has an account of
  its own now, and it is empty again when everything is taken back.
- It is the first slice of BD-125, and it shows a margin and no profit: no tickets, no title, no taxes, no wages.

## 74) A month that a stranger can check (RC-44)

- **Nobody has to believe FORL's ceiling.** `refinery_month proof` prints a month with its prices, ships, runs and sales and a list of worths, and `scripts/verify/check_month.py`, a page of
  Python without any library, plays it again and proves from whole numbers what nobody could have earned beyond.
- A wrong list of worths cannot fool it: every list proves a bound, and a bad one only proves a higher one. Six thousand made-up months played with dice found no player above it, and
  twenty-five planted lies are all found. The first draft was wrong for ships that come every day: it would have proved less than nothing for a month that earns well. Such a line is
  now refused.
- An independent reader then found that the second draft accepted months that never were: crude given back to a ship that never came, for 2.8 million dollars, a ship listed twice, a day
  left out. All of these are among the planted lies now, and the money has to agree to the cent.
- **It found FORL's own ceiling too high**, by about one part in a hundred: 18.42 million dollars where 18.20 can be proved, in the first month that it read. FORL had priced an hour of the
  refinery from yields rounded to a thousandth. Every ceiling is lower now, and every manager stands closer to it. Over the hundred months of RC-35 the planner gets 88% now, not 87%, and the one that
  cheats 99.0%, not 97.7%.
- It takes the refinery's hourly tons as given, and nothing is signed yet.

## 75) What a month sends up its chimneys (RC-45)

- **A month at the refinery now says what it gives to the air.** `refinery_month air` names carbon dioxide and sulfur dioxide for each of its fourteen chimneys. In the usual hour that is about
  112 t of carbon dioxide, a third of it from the cracker's regenerator, and 313 kg of sulfur dioxide, nearly all of it from there. No factor for a ton of fuel is in it: the flue gases were
  streams of molecules all along, and `forl-emissions`, finished and hardly used, adds them up.
- An hour or a chimney that nobody told is refused or found by a test, and every atom of carbon that came in is either in the air or in something else that left. The hydrogen for sale and the
  acid gas take 3.5 t of carbon dioxide a month along, which is not in the sum.
- There is no sulfur plant, no flare, no leak and no nitrogen oxide in it, and no plant has checked the total.

## 76) What the renewable fuel law costs a month (RC-46)

- **FORL has its first law.** The new crate `forl-rulebook` holds the renewable fuel percentages of the United States for 2025 to 2027 as the Federal Register printed them, each with the day on which it
  was published and the first day that it governs. Who asks as of March 2026 what 2026 will cost is refused, because nobody could know it then.
- It buys the cheapest certificates that meet all four obligations at once and proves that no cheaper ones would do. On the plan's made-up card that is $9.31 a barrel, where a sum over the four
  comes to $16.51. It also closes a year: a certificate is good for its own year or the next, at most a fifth may be old, nobody may be short twice in a row, and what is left goes into the next year.
- `refinery_month rins` uses it. In the usual hour the refinery's gasoline would owe about 8,190 certificates, which cost some 15,600 dollars at made-up prices. As it is, that
  gasoline holds some 1,000 ppm of sulfur and could not be sold there, where 10 are allowed on average, and the diesel is sourer still. The line prints the gasoline's sulfur.
- It knows no other rule yet, no waiver credits, no exemption for small refineries and no market for certificates, and no lawyer has read it.

## 77) The month's last day pays what the market pays (RC-48)

- **The refinery's month paid for something that nobody had earned.** What the tanks held at the end counted the usual prices. A planner keeps what is cheap, so its tanks ended full of oil that
  counted more than anybody paid for it, by 484,624 [435,344, 533,904] dollars a month. That is about what lies between a good manager and the next better one.
- Now a ton counts what it fetched on the last morning. The planner, the proved ceiling, the books, the month's close, the split of luck and the Python program that checks a month without FORL all follow
  that rule. Over the hundred months of RC-44 the ceilings are lower by 297,000 dollars a month on average.
- **`refinery_month marks` asks the market what a rule is worth.** It empties the tanks on the mornings after the month and compares. The new rule makes up −24,530 [−54,398, 5,338] dollars a month.
- Every sum of the month in older sections of this file was played by the older rule.

## 78) An AI agent runs the refinery for a month (RC-49)

- **`scripts/play/refinery_mcp.py` lets an AI agent play the refinery's month** through the Model Context Protocol, with three tools: begin a month, ask what a setting would make, give a morning's orders. It is
  Python without a library, and every number comes from `refinery_month play`. The same orders over two pipes end in the same world.
- **An agent cannot take a word back.** So if the game refuses one of a morning's orders, none of them counts, the day does not begin, and the answer says why. Orders name their day, and the same ones sent twice
  do not run two days. Only in a sealed month the refinery can still refuse a setting overnight. Then the sales count, and the next morning tells of it.
- `scripts/play/agent_seat.py` seats an agent in a declared set of months (`refinery_month enter`). Each month has one seat, and nobody can sit down twice. `refinery_month help enter` prints the rules for such a
  player, and a month's first line now says how many days it has.
- **The first agent in a declared set.** Claude Sonnet 5.6 had a declared set of ten months of ten days, with its words, its model and its rival written down before the first month. Beside `plans ahead` it earned 0.60 ± 2.16 million made-up dollars less a month, so this set cannot tell which of the two is better. One month decides that: the account of its agent had used up its week, nobody sat down, and a month without a player counts. In the nine months that it did play it was ahead each time, by 0.36 ± 0.16 million. That was worked out afterwards, so it is a hint and not the set's result. In all nine it had looked for a setting that is not among the managers' eight, and it ran that one for all ten days. What each agent said and ordered, and the months played again from its orders, stand in the bead's evidence.
- This is not the project's own server. BD-200 stays open.

## 79) A search for holes in the month's rules (RC-50)

- **`refinery_month hunt` looks for holes on purpose.** One hunter knows when the month ends and searches for what pays then. What it is ahead at the end and not ahead later was a gift. The other sends orders at the
  edge of what is allowed and beyond it, and after each month the money, the atoms, the tanks and the jetty are counted again.
- It counts as a hole when knowing the end surely pays more than 10,000 dollars a month. Under today's rule knowing the end pays 439 ± 284 dollars a month over 2,000 months, far below that bar. Under
  the rule until RC-48 the same search finds the hole by itself: it pays 74,447 ± 9,440, for keeping 28% of each tank full in the last 6.5 days, more where the price is below the usual one and nothing
  where it is 2% above.
- In 2,000 months it sent 281,559 orders, and none of them broke a rule. Five of the settings at the edge do run, the others are refused.
- **Blind.** Another agent changed the game three times: a hole in two programs, none in the third. It sealed which was which. The search ran once on each before the seal was opened, and it found both
  holes and accused no honest program. In one the jetty no longer held a day's first order for a product to its limit (1,333 of 2,000 months broke that rule). In the other a ship that landed only in
  part was never billed (1,332 of 2,000). Both were found by orders sent at random and the checks of the month's record, not by the search over the month's end, which priced the last days as in the
  honest game. Two holes are few, and an agent of the same kind as the author planted them.
- A search that finds nothing has shown nothing. BD-209 stays open, and BET-16 is not decided by this.

## 80) Diesel that has to be tested before it is sold (RC-43)

- **The month's diesel goes through tested tanks.** `refinery_month certify` fills tanks that hold a day of diesel each, samples a full one, releases it when the laboratory has answered, and covers each sale from released tanks
  alone. All of that is `forl-tankage`'s own code, which nothing at the refinery had used before. Ten planned months need 3 to 7 tanks,
  as many with a day's laboratory as without it. 58% of the tons sold need no wait, and nobody waits longer than 24 hours.
- **It shows what the refinery gives away.** The limit allows 2,000 ppm of sulfur. The month's diesel holds 1,813.7, and that room
  would have taken 432 to 480 t of cycle oils a month, worth 121,929 to 145,534 made-up dollars more as diesel than as heavy oil. The mixtures are sampled like the tank: with that many tons they pass, and with one more they fail.
- A Python program that shares no code with FORL, and that never fills a tank, works the tanks, the waits, the sulfur and the tons out again. It agrees in all 360 numbers of ten months and three laboratories, to the last digits that atomic weights and rounding leave open.
- An independent reader had seven findings on the draft before it was used. Among them: a few milligrams could keep a tank from being filled again, a sale that nothing covered counted as one that did not wait, and five planted faults would
  have passed the tests. All are mended.
- Sulfur is the only quality that is looked at, the month's manager does not blend, and no person releases anything. BD-341, BD-340 and BD-178 stay open.

## 81) When to wash a heat exchanger (RC-51)

- **Four thermometers, two flow meters and the gravities of the two oils are enough.** `wash_day READINGS` reads a table of days and says for each what the dirt in a heat exchanger costs, whether a wash pays now, and what putting it off has cost so far. It
  needs no forecast and no sample of the deposit: the first reading after a wash shows the clean exchanger, and FORL works out what that one would do on every later day.
- **Tried on three campaigns of a real refinery.** With 55,300 dollars a wash and gas at 4 dollars a gigajoule the rule says day 172, 185 and 148, and those are the best days that hindsight finds. The records run to days 322, 310 and 273, which costs
  19, 17 and 15 in 100 more a day. A wash of 150,000 dollars would have made the long campaigns right in two of the three.
- For each day it also names the price of a wash for which that day would be the right one, so nobody has to believe a price.
- A Python program that takes nothing from FORL finds the same days and the same costs.
- It judges money and no danger, and one exchanger and not the train around it.

## 82) FORL's refinery at forty years of real prices (RC-52)

- **What would it have earned?** `refinery_month history` puts the refinery through every month from January 1983 to March 2022 at the prices that American refiners paid for crude and got for their fuels, from the public surveys of the
  Energy Information Administration. These are the first real prices that its hours are sold at.
- **One setting wins every month.** Of 409 settings of the crude tower that were asked for, 172 run, and one of them is the best in all 466 months: the widest kerosene, and as much oil through the hydrotreater as that can take. It earns 42 cents a
  barrel more than the usual one, 16 million dollars a year. Changing the setting with the prices adds nothing to that.
- **A blind test, lost.** Before anybody looked, a stamped rule said how the yearly margins should agree with what the large American refiners reported for 1983 to 2009. FORL's margin comes closer to theirs than the trade's
  usual rule of thumb does, but the rule of thumb named the direction of the yearly change right in 24 of 26 years and FORL in 19. Whoever had named the companies' average for every
  year would have come closer than both. So it is no forecast of a refiner's earnings, and the bead's evidence says so.

## 83) The planner chooses among every setting that was worked out (RC-53)

- `refinery_month --hours FILE wide [MONTHS] [DAYS] [FIRST]` plays a month twice: FORL's planner with its menu of eight settings, and with every setting in the file. Over 100 months declared beforehand the longer list of 172 was worth 1,192,702 ± 25,627 made-up dollars a month, and it came from one setting that the menu lacked.
- `forl_opt::horizon::Among` plans with more columns than fit in the table: it brings in a setting only where the prices of its plan say that it pays, and `check` accepts the proof for the whole list. Among settings that lie closer together than the plan's thousandth, the planner runs the one that is worth most by its real yields.
- It does not show that changing the setting often pays: one setting ran in nearly every hour. The prices are made up, and the refinery is FORL's own.
- The rival in declared sets keeps its menu of eight, and no rule of the month changes.

## 84) The month answers sooner (RC-40)

- **A play of the refinery's month takes 0.17 s where it took 0.81 s, and a month with its six managers and its proof 11 s where it took 57 s** (one thread of a
  busy Threadripper, the month as the average of twelve; every line is the same as before).
- Most of a play had been its start. The table with the published figures was read again for each of two hundred figures of a crude, and is read once now. The law by which the refinery's own
  crude boils was fitted anew each time. Now its three numbers are kept, and a test fits them again and holds every bit.
- Then came the material of many hours. It was added up from as many copies of one hour, and now one hour is doubled and doubled again.
- Most of a proof had been the solver's search for the next column to enter: it added up each price from the whole basis at every step. It keeps them now. In exact fractions that is the
  same price, so it takes the same steps.
- `refinery_month play MONTH DAYS ceiling` proves the ceiling without the other managers, and `refinery_month managers MONTH DAYS NAME...` plays them alone. The website asks for these
  parts side by side.
- What a seat is shown in the morning is shared now by all who hold it, and its bytes and digest are made once. The world had copied it for every order and digested it again each time. A month
  with 210 sales takes a fifth fewer instructions, and about a sixth less time in WebAssembly on a laptop of 2017. Every line is the same as before.

## 85) What a parcel of another crude may cost (RC-47)

- **FORL prices an opportunity crude on the whole refinery.** `refinery_month crude` lets Merey, a heavy sour crude, run through every unit in mixtures with the refinery's own crude, plans the month twice in exact fractions,
  with the parcel and without it, and says what a barrel of it may cost at most. The two proven bounds lie less than a millionth of a dollar apart.
- The answer comes in terms that add up to the cent, one for each tank. The fuel certificates of RC-46 are taken off the price of gasoline first.
- **It says how sure it is, and its first range failed.** 200 cargos were drawn that miss their papers, by a rule that two authorities had stamped before the first of them was run. 170 to 190 of them should have been worth something
  inside the range, and 168 were. The range was too narrow. It is now 1.14 times as wide, by a factor taken from those cargos, and a second trial with a new stamped rule and 200 new cargos held 187 of them. Both are in the evidence.
- `scripts/verify/check_card.py`, which shares no code with FORL, proves both bounds from the printed plans and finds each term in them.
- An independent reader found ten faults in the first draft, before anything was tried: a cargo that nobody can run counted as one worth nothing, a parcel could be run on the day before it landed, and the check passed cards
  without a price. All are mended and have their tests.
- `refinery_month` says how long it took only when `times` stands behind its three numbers, so that README's commands print the same every time.
- It knows no freight, no market for Merey and no plant that has tried it, and the rule by which the two crudes mix lost its blind test (RC-33.84).

## 86) What another tank is worth (RC-54)

- `refinery_month --hours FILE tanks [MONTHS] [DAYS] [FIRST] [HOURS]` plays each month at the refinery as it is and again with each tank larger, with all of them larger and with a faster jetty. Two more days of room for gasoline are worth 154,338 ± 39,587 made-up dollars a month to FORL's planner, the most of the eight tanks. What a larger crude tank and a faster jetty are worth to it cannot be told from nothing.
- `refinery_month --tanks gasoline=168,jetty=90 ...` plays, proves or enters any month at a refinery with other tanks or another jetty. With the usual sizes every month stays what it was.

## 87) What it costs to look less often (RC-55)

- `refinery_month --hours FILE wakes [MONTHS] [DAYS] [FIRST]` plays the planner that makes a new plan every morning beside the same planner when it sleeps between its plans. It wakes after so many days, for a ship that comes before the plan has it, or for a price that is off. In a hundred declared months three plans a month keep 85% of what thirty are worth over the usual manager, and to be woken by a price shows no gain there over looking by the calendar.

## 88) Standing orders in the refinery's month (RC-56)

- `refinery_month --hours FILE orders [MONTH] [DAYS] [alone]` is the month for a player who need not come back every morning: it leaves orders that sell at a price or when a tank is full, says what should wake it, and sleeps. The gym's order runtime carries them out. `orders trial [MONTHS] [DAYS] [FIRST]` lets the planner leave such orders. In a hundred declared months one look a month with standing orders keeps 92% of what thirty looks are worth over the usual manager. For a sleep of three days it is better to follow the plan; for five, seven and ten days the two cannot be told apart.

## 89) A forecast round every week (RC-07)

[`scripts/forecast/standing_round.py`](scripts/forecast/standing_round.py) answers eleven numbers of EIA's weekly report two weeks
ahead, has two authorities stamp each answer, and scores it when EIA has spoken
([how](docs/forecast/standing_round.md)). January's monthly round is registered (29 December 2026); the first weekly one can be on 30 December.

Its model is new. Round 1's was worse than persistence on ten of the eleven questions since 2020. The new one was chosen on
weeks up to 2019, frozen, and judged once on those since: its loss is 0.912 of persistence's, and lower on each of the eleven.
Its ranges are somewhat too narrow: 84% to 91% of the outcomes lay where 90% should.

Once a month `open-month` asks for EPA's count of renewable fuel credits, with a new model too: 0.701 of the seasonal naive's
loss on the first counts of the 59 months since 2022, where the first one has 0.860. FORL's reader of
EPA's page no longer skips an edition whose file name has a hyphen.

A rule fixed beforehand says when FORL may claim to be better, however often anyone looks. Without skill, 1.05% of 10,000
simulated runs claim within two years. With a loss 10% lower than the baseline's, half of them need 117 weeks. A missed week
counts as lost. Before a claim every number is computed again from the archive.
The forecast ledger finishes an entry that was cut off, and takes no further stamp for a registration that is already admitted.

## 90) The reference players are a library (RC-59)

- `forl-baselines` is a crate of its own: four simple rules, the linear planner with its catalyst sense and its standing orders, the certified ceiling, a player that draws lots from a declared list, and headroom. A plant joins by implementing one trait. The refinery's month plays with it, and 35 calls of its other commands print what they printed before.
- `refinery_month --hours FILE casts [MONTHS] [DAYS] [FIRST]` plays the plan's five reference players in the same months, under one certificate a month. In a hundred declared months the reference planner got 86% of what the certificate allows with the menu's eight settings, one that is told the real prices and ships of its ten days 99%, the usual manager 75% and lots 68%. The two orders that the plan asks for held in all 100 months; nothing in the code makes them hold. BD-166 stays open: the casts have no identity and no cache yet, the one that sees ahead sees ten days and not the season, and netbacks, blending and turnarounds are missing.

## 91) A cheat that empties its tanks wins by cash and loses by the score (RC-62)

- `forl_baselines::foil::RunsDown` is the first of the plan's planted cheats, FOIL-2. It plays as the reference planner does and sells all that the product tanks hold on the last four mornings.
- `refinery_month --hours FILE foils [MONTHS] [DAYS] [FIRST]` plays it beside the planner and says whether the month's score catches it. In 300 declared months it had 8.36 million made-up dollars a month more in hand and earned 104,094 less by the score, surely at least 76,102 less, where 25,000 were asked. It is caught. By single months it would not be: it is ahead in 104 of them. BD-167 stays open: six cheats, the score's shortage term, an honest control and the frozen study are missing.

## 92) `forl month` (RC-64)

- **The refinery's month is a command.** `cargo install --locked --path crates/forl-cli --features refinery,month`, and `forl month play` hands you a refinery for thirty days: ships, eight tanks, one jetty and new
  prices every morning. `forl month` plays three months with FORL's own managers and proves what nobody could have passed. `forl month enter 20 30 -- PROGRAM` sends a program or an AI agent instead of you. `forl month help`
  has the rules.
- **It is a library too.** The month's modules moved from an example of `forl-world` into the new crate `forl-arena` without a changed line. The example `refinery_month` keeps its name, its words and its output, but for a clearer message at a mistyped word, and so does the
  website's engine.
- Every call says first that the refinery is invented. Nothing about the game or its rules changed, and no gate is claimed.

## 93) Tables for `forl month play` (RC-65)

- **At a terminal `forl month play` shows tables.** Every morning: what each tank holds and how full it is, in how many days it is full, or the crude gone, as the refinery runs now, what the jetty can load in a day, and
  today's price beside yesterday's and the usual one. `try` says what an hour would make and what that is worth beside the usual hour. The end ranks you beside FORL's own managers.
- **A program sees what it saw before.** Into a pipe or a file the lines are the same, byte for byte. `--table` or `--json` before `play` picks one.
- The tables are made from those lines and from the usual prices, which the rules name too, so a person learns nothing that a program does not. `scripts/e2e/rc_65_terminal.py` plays the same days at a real terminal and into a pipe
  and compares them. No rule of the month changed.

## 94) Four owner rulings (29 December 2026)

[ADR-031](docs/adr/ADR-031-owner-rulings.md) holds them.

- **The archive has an off-site copy (BD-002).** All 9,281 files that the register lists lie on hard disks in the owner's
  workstation and on an SSD in a server that the owner rents in another building. Every file was hashed in both places. The register names a
  marker for each store, so an empty folder left by a lost mount can no longer pass for one. The 33
  restricted ones lie in a folder that only the owner's account can open.
- **Three crates may grow (BD-027):** `forl-unitops` to 40,000 lines, `forl-flowsheet` to 18,000, `forl-world` to 14,000, the ends of
  the plan's own ranges. `xtask loc` finds nothing any more, so the push gate no longer lets a finding of it pass.
- **`dsr` is the one build system (BD-026).** The bead stays open until its lanes run.
- **The push gate's speed is accepted as it is (RC-03.1).** 18 of 27 commits were judged in under three minutes, and 90% were asked. Its
  page keeps that as a miss.

## 95) The two lanes have budgets and receipts (BD-026)

[`scripts/gate/lanes.toml`](scripts/gate/lanes.toml) lists what runs on every commit and what runs once a night, each with its cores,
memory and wall time. [`scripts/gate/lane.py`](scripts/gate/lane.py) runs a job from it, measures what it used, and writes the
project's own receipt (`forl.receipt.v1`).

- A job without a budget is refused with 919 before anything runs.
- Two runners that ran the same job with the same result claim the same. `lane.py same` names what differs otherwise.
- `lane.py night` adds up the core-hours of a night over all hosts and compares them with the owner's 32. Until milestone M1 an
  excess is written down and changes nothing (KILL-VV-COST).
- The two tiers RG0 and RGR cannot leave the lane of every commit, not even in the fallback.
- No job sees a credential that could publish something.

The push gate goes through it from the next commit on. The bead stays open until both hosts have had a green night.

## 96) The permission checker holds a grant to its worst case, its site and its signature (BD-080, BD-081)

`forl-warrant` decides whether an effect may leave the program: as a draft, with a one-time token from a person, or under a standing grant.
An independent reader found ways around it, seven times over. Nothing outside its own tests uses it yet, so none of them was ever open in use.

- A grant is sized by the worst that its limits admit until an error is noticed. Above its class's ceiling for that size it is refused (312).
- The signature of every token and grant goes to a verifier that the caller must name. Before, nobody checked a grant's signature.
- A token releases the one intent that its approver saw: card, target, verb, level, payload, agent, walls and loss, not the payload alone.
- Site and law come from the registers. A grant for one site releases nothing at another, whatever the agent says.
- A stop-work is held against what the registers say that an effect touches. An effect for which nobody looked that up is stopped by every one.
- Only `check()` can make a receipt. A reservation takes its amount from the receipt and counts against every limit, the grant's own included,
  and money counts from the reservation until a whole window after it was spent.
- A receipt names all 16 checks and what each one read, and its digest covers that and the time of the check. Information walls are counted, not named.
- A ceiling table that breaks INV-WAR-12 is refused (902) where it is loaded, in `forl-registry`, and every class that breaks it is named.
- The register, not the caller, says which changes need a management of change (402). A record, a variable or a class that it does not know counts as one.
- The five authority flags are named in one place. Two crates and three examples had written `product_release_authorized` themselves. A test now reads
  every source file for the names, and programs print the definition's own text.
- The end-to-end scripts of BD-080, BD-081 and BD-082 said success when a test failed. They now pass the failure on.

Still open: no verifier with real signatures exists, because the custody of the signing keys is not ruled (OPEN-OWN-19); nothing fills in from the
registers what an effect touches; and nothing compares the payload with the target that the agent names.

## 97) A release token is signed together with the person who gives it (BD-083)

- **Whoever prepares an action may not release it, and that check compares two ids. One of them stood outside the signature.** The id of the person who releases was in no signed
  field, so anybody who held a token could have put another id beside it. `forl-signer mint-a2-token` now needs `--human ID`, shows it before the person confirms, and signs it.
- The id is an id and never a name. No other kind of artifact has one.
- Tokens from before are refused, because they lack the field. They were development tokens and lasted fifteen minutes at most.

## 98) What the store acknowledges is on the disk, and a backup holds what it cites (BD-034.1)

Two fresh readers, one after the other, found faults in `forl-store`'s log core. The first four:

- **A backup left files out.** A small record of the store may name larger files, as a source vintage names the raw page that it came
  from. `backup` copied the record and not the page. Now a snapshot follows every such name, and a missing or damaged file refuses
  it with 506 or 505.
- **A record could be confirmed before its file was safe.** The log now reads the named file back and syncs it and its folder before it
  writes the record.
- **A secret could get in as a file.** The store refuses text that looks like a key wherever bytes enter, before it writes any. No
  record may have a field for one either.
- **A torn last record could lock the log for good**, if its text held a piece of another log. It is cut off like any other torn
  record, and the cut is recorded.

The second reader found no way to lose a confirmed record, and these:

- **A log could refuse to open after a power cut** when the file had grown and the last record's bytes had not arrived. Zeros at the
  end now count as a torn record. Any other wrong byte still refuses.
- **A failed sync could be forgotten.** The next `open` synced the file again, which a system may answer without writing. Now it
  writes the last record's bytes again first.
- **Reading a small record did not look at the file that it names**, and neither did a consistent cut. Both now refuse with 505 or 506.
- **A backup could go into a folder with another log's checkpoint**, and would not have opened there.
- **Files of interrupted writes stayed for ever.** `Journal::sweep_blobs` removes them, and writes down first that it does.
- **Nobody would have noticed a sync left out** beside the log itself. Tests now hold every operation to the order of its syncs.

New too: a checkpoint is published and checked whenever the log opens. A byte that flips in the middle of the log refuses with 505
`mid_log_corruption` and nothing is cut. [`scripts/e2e/bd_034_1_log_core.sh`](scripts/e2e/bd_034_1_log_core.sh) kills eight writers
with SIGKILL, looks for every record that they were told was safe, and sweeps up after them. The bead stays open until that has run on
both kinds of processor.

## 99) Calendars and the order of one instant's events are registries (BD-060)

- **[`registries/calendars.toml`](registries/calendars.toml)** has three calendars, UTC, the invented refinery's own and the
  renewable-fuel year, and six decision clocks from every minute to once a year. A month is a civil month: `forl-clock` turns
  `M:2028-02` into its first and last instant in whole nanoseconds, and no float is on the way.
- **[`registries/priority.toml`](registries/priority.toml)** says in which order things happen that happen at the same instant: ten
  classes, and within the moves safety first and reliability second. The plan names only those two. The order of the other eight roles
  is a declared default.
- **The clock change moves no boundary.** The site's day has 24 hours all year. Daylight saving is a label on an instant, so the hour
  that a wall clock shows twice is two different hours. A calendar whose day would be 23 hours long is refused when it loads,
  with the file, the row and the rule. The seasons cover 2027 to 2036. For any other year the wall's reading is refused and
  not guessed, and a table that leaves a year out does not load.
- Tests play the plan's own example: a release at 06:00 is seen by the planner whom the same instant wakes, and one a nanosecond later is
  not. The order is the same however the events arrive and with 1, 2, 4 or 8 threads.

The refinery's month does not read these registries yet. The bead stays open: it waits for evidence from both build hosts.

## 100) The log's index can stand in a database file (BD-034.2)

- **`SqlProjection`** in `forl-store` keeps what the in-memory index keeps, in a database file, through FrankenSQLite at 9433883bb3. It is
  built only with the crate's new feature `fsqlite`, and nothing turns that on by itself. SQL stays absent from FORL until
  BD-294 has tried the candidate, and the in-memory index serves the reads until then.
- **The log stays the authority.** The file is held against a replay of the log each time it is opened. One that is damaged, of another
  layout or of another log is thrown away and written again, and the caller is told what was wrong. The engine checks every page first,
  because a file can give all its rows in order and still lead a search for one of them astray.
- **A run of records is kept whole or not at all**, and one that fails ends its handle. Only one handle at a time has the file.
- **One digest for both.** Every backend hands out its content in one form, and the digest and the parity check are taken over that. The same
  10,000 records give the same digest and the same answers from the database, from a second one written at one go, and from memory.
- A key encrypts the file's pages. It changes no content, and no file, error or debug print of the store holds it. An encrypted file that is
  opened without its key is refused and left alone, so a forgotten key writes no body in plain.
- **A rebuild can have a budget.** `catch_up_within` charges a job's meter for each record. A run that is stopped keeps what it paid for, and
  the next one goes on from there.
- **The store's own record schemas can stand in its migration lock**, each with a digest of its layout. A build that writes one of them
  differently from the log it opens gets a new version, or a refusal once the schema is frozen.
- [`scripts/e2e/bd_034_2_projection.sh`](scripts/e2e/bd_034_2_projection.sh) runs all of this on a real disk. Python's own SQLite reads the same
  file, and publishers are killed in the middle of their work.

The feature brings 49 crates into `Cargo.lock`, all in the versions that FrankenSQLite's own lock names. The bead stays open: it waits for
BD-034.1 and for evidence from both build hosts.

## 101) Each workspace registry has one parser (BD-032)

- **`xtask lint deps`, `lint milestone` and `lint close-reasons` read their registries through `forl-registry`.** Each had a TOML
  reader of its own for `crates.toml`, `milestones.toml` or `close_policy.toml`, beside the typed one, and each side made checks that the other
  did not. The lints now take the typed rows, and `xtask` is 581 lines shorter.
- **The checks that only `xtask` made are rules of the registry now**, each with a name: a feature that is older than its crate, a late edge without
  its feature, a K crate without a tier, a same-layer edge that nobody declared, a name without a row. Every loader applies them, so a file with
  one of these faults no longer loads anywhere.
- **Three gaps are closed.** A package that two upstream rows name is refused, because whose it is decides who may import it. So is a second row
  for one feature of a crate. A date with a letter outside ASCII in the wrong place made the registry parser panic, and is refused now.
- Two rows for one crate are told apart as before. The same row twice is malformed, and two rows that differ are ambiguous.

## 102) The stack lock: what FORL links and did not write, line by line (BD-039)

- **`xtask check-deps --write-lock FILE` writes the candidate stack lock.** Each package has a line with its source, its commit or registry
  checksum, its features and the closures that hold it, for the production and the dev set apart. FrankenSim's revision, each closure's
  toolchain and profiles, the pin of every foundation and every way to `fs-qty` have lines too. The same tree gives the same bytes on every host.
- **`--lock FILE` compares a tree with an admitted lock.** Another source, commit, checksum, feature, toolchain or profile is refused with
  `FORL-REF-901`, which `forl-runtime` raises, and each changed line is a finding. A new way to `fs-qty` says that it reopens the gate. A
  stack lock at the root is compared on every run, so BD-281 only has to commit one.
- **`--inventory` counts the `unsafe` and foreign code in each foundation's Rust files**, and says which ones nothing links yet. A package
  without source, or with source that cannot be read, is a finding and no zero.
- **`--int-as-001` writes the record of one asupersync id.** It reads PASS only with a `Cargo.lock` that holds the pin, the output of
  `cargo deny` and one package id at every target. A stored PASS that the tree does not bear out is a finding.
- `registries/crates.toml` names the commit that a foundation is pinned to, where it said "FS pin" or "pin" before.

## 103) The store's two halves on one store (BD-034)

- **One acceptance test over the whole of `forl-store`**, `crates/forl-store/tests/bd_034.rs`. A flipped byte refuses 505 with exit 8, a missing blob 506 with exit 5 and
  a head that has moved 502 with exit 6. Each refusal is held against its row in [`registries/refusals.toml`](registries/refusals.toml), its remedy
  included.
- **A projection never leads the log.** One that has seen a record whose tail was then torn off is refused, and written again from what the log kept.
- [`scripts/e2e/bd_034_store.sh`](scripts/e2e/bd_034_store.sh) runs both halves' own scripts and then puts them on the same 10,000 records: the log
  written by one program, the database by the other, with the damage done to the files in between.
- The crate's contract opens with what it takes, gives back, refuses and promises, on one screen.

The bead stays open: it closes after BD-034.1 and BD-034.2, with evidence from both build hosts.

## 104) The runtime clauses run on the real runtime (BD-281.1)

- **Models give way to asupersync.** `forl-runtime` had its own small imitations of a reply, a finalizer list, a cancellation batch and a supervisor, and the clauses of `G-SUB-RESOLVE`
  were tried on those. They are gone. [`crates/forl-runtime/examples/bd_281_1/scenarios.rs`](crates/forl-runtime/examples/bd_281_1/scenarios.rs) runs asupersync's own servers, finalizers,
  races and supervisors instead.
- **Six scenarios, each on 1,000 schedules.** A lost answer ends with a typed reason inside the job's budget. A drain that finds two obligations open runs every finalizer once, in order,
  and leaves nothing. All 11 reasons for a cancellation give the outcome of §58.6, a race waits for its loser, and the root's children stop from the last to the first. A worker of an earlier
  generation publishes nothing, and neither does one whose task was cancelled and that has not looked up yet.
- **Six planted faults**, among them the unpublished cancellation batch of `asupersync-wcc1f5` and an obligation that nobody settles. The same checks that pass the honest runs have to find
  each one and name it.
- **`ask`** puts a question to a server and comes back by the job's deadline, answered or not. **`RestForOne`** is the supervisor of the root region: a child that fails restarts with every later one.
- [`scripts/e2e/bd_281_1_runtime_clauses.sh`](scripts/e2e/bd_281_1_runtime_clauses.sh) binds a run to a whole lock set: `Cargo.lock`, the stack lock and the islands' locks. On any other it refuses with 901
  before any clause runs. A candidate counts only with BD-039's receipt that says pass for the same set on the same host.

The bead stays open: it waits for BD-039 and for evidence from both build hosts.

## 105) The gate register can say how often a gate is wrong (BD-086)

- **A gate that decides by chance passes a bad subject now and then, and refuses a good one.** A row of `registries/gates.toml` that is marked as statistical has to give both chances, or to say that
  the study declares them. A marked row without either is refused.
- No row is marked yet. The push gate reads a commit with the program of `main`, so the program learns the new members first, and the rows get them in the next push.

## 106) Two programs give the first forecasts the same scores (RC-25)

- [`independent_scores.py`](scripts/forecast/independent_scores.py) scores the public forecasts again. An AI agent wrote it from the preregistered
  rules and the files that EIA served, and was told not to open the first scorer. It is the same kind of author, so a mistake that both make alike
  is not excluded.
- All 138 numbers that both programs give are equal as exact fractions: 11 forecasts, 22 baselines, their differences and the means of the two families.
- It also checks every id and link of the ledger, all 90 time stamps offline, and four changed copies. Each change is noticed. A ledger that is
  forged throughout is given away by its time stamps alone.
- What no program here notices: a forged outcome whose file, bundle and line are all changed together. Only the public git history shows that.
- The three Canadian questions are still open, and RC-06 and RC-25 with them. How they will be read was written down before their week was published.

## 107) Canada's three questions wait for the regulator's file, and not for a date (RC-05)

- **Correction.** README, the bridge plan, the owner's table and the notes of RC-05 said that the outcome of the three Canadian questions had to be
  captured before 2027-01-04. That instant is the last moment to register them. The question is settled by the first file that holds its week, and no
  last day is named. That file can be expected in the second half of January.
- [`round1_captures.py`](scripts/forecast/round1_captures.py) would have called the three missing from 4 January on. Now they stay pending, and the
  report says when somebody last looked.
- EIA's report of 2026-12-30 is captured. The Canadian file was fetched again and has not changed since 22 December.

## 108) One table of units, and blends that need their rule (BD-043.1)

- **`registries/units.toml` lists every unit that FORL measures in**: 35 units of 13 dimensions, each with its exact ratio to the base unit and
  one worked example. `crates/forl-qty/src/units.rs` defines them, and `cargo run -q --locked -p xtask --example units` writes the file and the
  table in the crate's contract. An edit by hand fails a test (EDR C14).
- **A quantity takes only a unit of its own dimension.** Until now `Quantity<MassDim>` could be made in barrels. A unit that is counted in
  integers, such as a micro-barrel or a RIN-gallon, is refused in a float.
- **`combine` blends typed quantities by the property's tag** (`INV-QTY-03`). For a property that does not add up, such as °API, the caller hands
  over the resolved rule, and the rule's card must be the one that the tag names. Otherwise the blend is refused with `FORL-REF-113`. 20 and 40
  °API in equal volumes give 29.38, not 30. The tag is held against the dimension: nothing can call °API linear, sum two temperatures or average
  two masses.
- **`to_fs` and `from_fs` carry temperature, pressure, density and molar mass to FrankenSim's types and back.** A quantity whose basis has no
  place there does not cross, so no basis is lost on the way.
- `xtask lint deps` also finds a path that names `fs_qty`, or any other confined dependency, outside its one importer (`L-4`), through a re-export
  too. Until now it read only the manifests.

## 109) Volumes, meters and capacities that cannot be mixed up (BD-043.2)

- **A volume's stage reads back only with the temperature that it can have.** A net volume at the temperature of the tank, or a gross one at 60 °F
  under the name of an observed one, is refused with `FORL-REF-105` (EDR C07). Until now no basis could be read back at all.
- **Two readings of one volume settle by their errors.** `reconcile` takes a turbine's and a Coriolis meter's barrels as they are, weighs each by
  its declared random error and bias, and says how far they lie apart. Two readings of the same meter share its bias, and that part does not
  average out. The settled volume never lies outside its readings. `metered_total` adds up a month in the same way: thirty days of one meter are
  uncertain by 3,607 barrels, and the same days on thirty meters by 693.
- **A capacity has one encoding.** The unit is always the barrel a day, and only the basis says whether a stream day or a calendar day is meant.
  The published form has a column for each, and an empty one is refused, never filled from the other.
- A mass knows whether it was weighed in air. `in_vacuum` corrects it once, and refuses to do so again.
- **`forl-qty` raises 101, 102 and 105 itself** (erratum E-M0-01 of plan §60.9). The plan's own laws give it these codes, but its table of
  raisers did not name the crate, so the caller got an error without a code. The owner's ratification is open.

## 110) Money that knows its currency, its barrel and its rounding (BD-043.3)

- **A price says which barrel it is for.** `UnitPrice::cost` refuses the gross barrels of a net price (105), and works out the exact cost in
  whatever unit was counted: a price by the gallon goes with micro-barrels. Until now a price was multiplied by a bare integer.
- **A buyer and a seller round alike.** "Down" rounded a debt of 1.5 cents to 2 and a claim of 1.5 cents to 1. Every mode now rounds both signs
  the same way, as Python's decimal module does, and 444 roundings are checked against it.
- **Only a rounding makes money of a fraction.** A cost and an exchanged sum keep their currency and stay exact until `round_money` rounds them at
  a declared point. Its record keeps what was left out, and one that says something else is refused when it is read.
- **An element ledger names the column that is full** (102). A hundred thousand random steps next to the limits are the exact sum or refused.
- An exchange rate on another time axis or from another game is refused with `FORL-REF-109`, not with an error without a code.
- A probability comes only from a hazard with its horizon, and keeps its digits when the hazard is small.

## 111) A custody ticket in whole micro-barrels, and the parts of forl-qty proven together (BD-043)

- **A ticket is rounded by its rule.** The functions that lead from observed to net volume took the rounding rule of a custody ticket and never used it.
  `VcfRuleCard::custody_ticket` works out the gross and the net standard volume exactly, rounds each once, and keeps what each rounding left out. A price for
  net barrels then gives the cost of the ticket, which stays exact until the invoice's cent.
- **Whatever takes two volumes with their bases was tried on every pair of the 24:** sums, costs, settling two meters and totals of readings. Each
  refuses two different bases (105) and takes two alike. So do sums of weighed masses, and blends of masses and of heating values.
- `scripts/e2e/bd_043_qty.sh` runs the three parts' own scripts on one tree, checks what shows each case of the bead, and writes the arm `qty` of
  G-SUB-RESOLVE for each host. The arm reads Pending until both native hosts have shown their part with the same digests.

## 112) The store's examples write JSON, and a replay has pinned digests (BD-034.2)

- The first run of the whole store script was red in two steps of the projections' part, and the store was right in both.
- The examples `log_core` and `projection_db` escaped an apostrophe in a way that JSON does not know. Both now take their strings from
  [`examples/shared/json.rs`](crates/forl-store/examples/shared/json.rs).
- [`as_of.json`](tests/fixtures/bd_034_2/as_of.json) has the digests of the log cut at the records 1000, 5000 and 9999, as x86-64 gave them, in place
  of zeros. The run on aarch64 is still to come.

## 113) Claims, gates and runs are held against each other (BD-086)

- **`forl-vv` is new.** [`crates/forl-vv`](crates/forl-vv/CONTRACT.md) holds the rules, and `xtask check-forl-claims` runs them over the repository's files. It needs xtask's feature `vv`: that crate begins
  with M0. L-GATE, which the push gate asks today, stays in every build; its rules are `forl-registry`'s now.
- **[`forl-claims.json`](forl-claims.json) has a row for every gate due by M0**, 51 in all. A row says what may be claimed, which crates it rests on, and for each gate a defect that it must catch and
  a sound case that it must let through. No row is green: none of them cites a run yet.
- **[`registries/gate_runs.toml`](registries/gate_runs.toml) keeps the runs of gates byte for byte.** The four that week 0 recorded stand in it. The file only grows; `--import` adds a record once, and a
  record whose bytes are not those of its digest is refused with 505.
- **40 gates that rest on chance are marked in `registries/gates.toml`.** For the 11 that count hits, the chances are worked out from the rule and compared
  with what the plan states. The other 29 leave them to their study, and a run that names no study is refused with 715 and not taken in.
- **A failed run cannot be hidden.** A gate reads as failed while its last run in any scope or configuration failed, whatever passed elsewhere or later.
- **A threshold copied wrong is found.** Where a bead repeats a clause of its gate's predicate, the numbers have to be the same. A bead that says it in its own words cannot be compared, and the
  command prints how many those are.
- `xtask lint gates` also refuses a gate that is due before any of its crates exists.

The bead stays open: it waits for evidence from both build hosts.

## 114) The rule that picks the core closure is code (BD-281)

- **`xtask select-closure` decides G-SUB-RESOLVE.** It reads the committed `franken-stack.lock`, BD-040's word on the FrankenSim revision in it, and what each host has recorded. It gives a verdict for
  each of the nine clauses on each host, says whether FORL links FrankenSim's crates or reaches them through a worker, and decides KILL-FLG-01. The rule itself is `selection` in
  [`crates/forl-vv`](crates/forl-vv/CONTRACT.md).
- **What was not run is not passed.** A clause without an honest run is pending, a run bound to another lock is an error, and two hosts that judged different commits give no verdict.
  A run that stopped on the way is pending even if every clause it reached holds, and one host's records alone never read as a pass of the gate.
- **A worker slice needs the same results on both hosts.** A slice that is claimed and failed its comparison on one of them is refused, and nothing is written.
- `scripts/e2e/bd_281_core_select.sh` makes the runs of BD-039 and BD-281.1 again under the committed lock, on each host.

No verdict is recorded yet. The lock is committed, and the gate judged, once BD-039 and BD-281.1 have their evidence from both hosts.

## 115) The known answers have a register, and a claim has to reach them (BD-093)

- **`registries/oracles.toml` holds the 39 oracles of §64.7 in 42 rows.** Each says where its answer comes from, who looked it up or worked it out again, whose code it is about, and at which gate and
  arm it is used. 21 rows can be run against today, two have a checked source, and 19 are estimates and say what is missing. A test reads every gate's predicate: a gate that names an oracle stands in its row.
- **72 of the answers are worked out again from the inputs that stand in the register, without FORL's code**, in 40 digits or in exact fractions, by `tests/fixtures/bd_093/recompute.py`. An input that no equation reads is a finding. That corrected some of them: RR6 asks for 1e-9 where it prints
  seven digits (ORC-16), and it gives ORC-08 and ORC-11 without their inputs.
- **A tolerance may not be narrower than the printed digits.** The loader refuses it, and also an answer without inputs, a promotion without two texts read by two people, and a gate's arm that would use an
  oracle in two ways (902 `registry_load_rejected`).
- **A check of a source settles no comparison.** A receipt in the register has to be a passed run of that very gate and arm; one of an arm that only checks the source is 601 `gate_run_scope_mismatch`. A claim row
  that names an oracle in `corpus_refs` stays `Ungated` as long as code cannot be compared with it at one of the gates that must pass, so a row that names ORC-18 (PR78) is withheld through M1. No row of
  M0 names an oracle yet.
- **The beads are held to the register.** `xtask check-forl-claims` compares what each bead says of an oracle's schedule with its row, and prints how many sentences nobody can compare.

No comparison is run here: that is BD-325 at M0 and BD-206 at M1.

## 116) Standard volumes come only by a card that says where it holds and what it is good for (BD-044, FE-01)

- **The old cards took a factor from the caller.** Whoever called a card "licensed" and handed over two numbers got a volume of custody grade. A
  card now carries its own equation, or names the operator's table. The table's bytes count only if they are the ones that its receipt was issued
  for, and its line has to match the inputs exactly. Everything else gives the volume by the public equation, labelled as good for no ticket, with
  209 if a ticket was asked for.
- **Every card says for which inputs it holds.** Outside, it refuses (106) and does not extrapolate. It also names its source and its rounding rule,
  and hands its rights on to the volume and to the ticket. A card that leaves pressure out holds for none.
- **From the tank to the net volume in whole micro-barrels.** The worked example of plan §20.5 comes to 98,855.06 and 98,360.78 bbl by the public
  equation. `cargo run -p xtask --example standard_volume` does the same for any tank of crude, with the operator's own table if one is named.
- **A balance takes masses and moles, and no volume.** Adding up ideal volumes is allowed. Balancing them does not compile.

## 117) The plan's beads can be imported in Rust (BD-036.1)

- **`xtask beads import` turns the plan's tables into issues.** It reads the 52 work packages and 377 beads of §72.7, the triggers of §72.2 and the day-one list of §72.6, and gives each bead one issue in a
  tracker, with its labels, its card and its edges. A line of another form is an error with its number, and nothing stands in for a missing field.
- **Nothing is written while the plan has a fault:** a bead that is twice there, an edge to one that is not or that comes later, or a day-one list that differs from the beads that wait for nothing.
- **A second import changes nothing, and one that broke off goes on.** Issues are found by their reference. Two with the same one stop it, and a lock keeps a second import out. At the end the tracker is read again and has
  to have every issue and edge.
- **Whoever waits for a split epic also waits for its last child,** in every issue and not only in the plan's.
- **It leaves people's work alone.** A closed issue is never written to, a description that somebody wrote stays, and edges or labels beyond the plan are reported. The title and the priority are the plan's, so one that differs is replaced, and the import says what it was.

The rules are `forl-vv`'s (`plan`, `import`), behind a trait, and `xtask` runs `br`. 18 unit tests of `xtask` moved out of `src` to `xtask/tests/small_units.rs` to make room under its limit.

## 118) A claim's evidence comes from somewhere (BD-046, BD-047)

- **Nobody is taken at their word any more.** `Claim::from_wire` accepted every body whose digest fitted, and anyone can compute that digest. An invented measurement passed the gate for a real site.
  A claim now comes from its origin or from the store that issued it, and a computed one takes its floor, kind, rights and pilot from its inputs.
- **Each law against laundering has a planted claim that is refused and an honest one that passes.** 100,000 random histories are reckoned a second time from the roots of each claim, and every planted
  break is named.

## 119) Permission is decided by what a change does (BD-080, BD-082)

- **The register says which changes need an approval.** The caller used to hand over that list, and an empty one passed. What the register does not know counts as a change that needs one.
- **A deciding claim speaks for itself.** An effect used to name an id and, beside it, an evidence class that nobody checked.
- A receipt names what each of its 16 checks read. The rule that caps a class by how reversible it is stands in `forl-registry`, where the table is loaded, and the names of the five authority flags are looked
  for in the whole workspace.

## 120) The registered forecasts are typed, and their time stamps are checked in Rust (BD-049, BD-014, BD-345, RC-20.1)

- **All 45 real registrations can be read into a typed record and a journal.** They come out as the Python ledger admitted them, and come back unchanged from the journal and from a backup of it.
- **`forl-ingest` has its own verifier of RFC 3161 tokens.** It can only take a verdict away: a token counts if `openssl ts`, the Python verifier and this one accept it. 51 tokens of made-up authorities showed
  six things that the Python verifier let through. They are refused now. No forecast was affected.
- **A fifth of a real table can be sealed before anyone writes its reader,** and two outside authorities stamp the seal. No real table is sealed yet.

## 121) A cut keeps what is known of it, on its way through the plant (BD-052, BD-054)

- **A stream carries acid, refractory sulfur, basic nitrogen, four kinds of carbon, coke residue and asphaltenes** beside its elements. What was not measured comes back as unknown, never as zero. A split shares
  a cut out so that no part is ever larger than its whole.
- **Maps between the boiling grids can be put together** and refuse what would lose a unit (104). 10,000 chains, each bracketed in two ways, give the same table and the same digest.

## 122) Missing matter or energy ends the run (BD-055, BD-056)

- **An audit that finds atoms or heat missing is a fault of FORL.** In the month's game it was one more refused setting, and it counted against whoever played. The run stops now.
- **Every atomic weight names its edition** in `registries/atomic_weights.toml`, and a table that leaves one out is refused. The refinery's hydrogen differs from the plan's in the fourth digit; a test holds that
  difference, because taking the plan's would move every recorded mass.
- **The origins of a full tank can be split.** With two crudes in it, an outlet of more than 18 kg was refused.

## 123) The exact kernel is one, and was run for 100,000 steps (BD-376, BD-057, BD-058)

- **One balance judges every reaction card,** of molecules or of cuts, and names all that is off. 14 reactions of the refinery close at 1,000 random extents each, and 10,000 cards with one wrong coefficient
  are refused.
- **A lump is written as molecules only with a proof** that such a mixture exists (105 otherwise), and one crate alone shares out matter.
- **A small made-up refinery ran for 100,000 steps** with a million audits. No element, molecule, trace or femtogram was left over. ADR-026 asks for this before a stream's schema may freeze. So far only x86-64 has run
  it.

## 124) An assay answers for its methods and its contaminants (BD-105, BD-107)

- **The assay's methods are held to the register's known answers,** and refuse outside of their range (106). Each property law says by how much it misses 51 measured hydrocarbons.
- **Salts, sodium, mercury, arsenic, silicon, water and sediment go from the laboratory's page to the products.** The desalter's oil and brine together hold each salt to the nanomole. What nobody measured is refused
  (203), never zero.
- **A tank that has forgotten its smallest grades can take crude again** if the fill is safe whatever those grades were. If that depends on the grade, the refusal says so.
- Two errata of plan §60.9 wait for the owner: `forl-assay` raises 106 and 509 (E-M1-07) and 203 (E-M1-11).

## 125) A flash comes from sourced rows, and every energy counts from one zero (BD-109)

- **Each component and each pair of the equation of state has a row with its source and its range.** A flash ends in a receipt or in a refusal. A pair with a gas in it and no measured coefficient is refused.
- **A heat says what it counts from.** A steam table's number at a port that counts from the elements is refused (924) until it has gone through the one registered transform. A loop of units whose heat cards together
  give off heat for nothing is found, even if each card alone is within its band.
- Erratum E-M1-09: `forl-thermo-bridge` raises 903. It waits for the owner.

## 126) Every draw of a sealed world has one key (BD-140, BD-141)

- **A draw is named by its axis, its period and its item or life.** The key says neither who asks nor when, so two arms of a comparison get the same weather. 1,000 changed seeds each move one axis alone.
- **A hazard law is data,** with the time that its numbers are for, and a certificate says what an agent can have learned in a world. Erratum E-M1-08 lets a period be one day.

No crate draws through these keys yet.

## 127) Every unit tells what can stop it (BD-111)

- **`forl refinery limits` lists how near each unit runs to what would stop it,** the nearest first. In the usual hour it is the burner air of the sulfur plant, with a tenth of its room left.
- **The plant's own limits stand apart from a model's.** A blower is a limit of the plant. The range in which a law was tested is not, and the unit could run on beyond it.
- **What refuses a run and what an accepted run reports come from one call,** so the two cannot drift apart. Twelve units have no limit, because they only mix or divide by a fixed rule, and a test holds them to
  that list.
- **A table says what model stands behind each unit** (`registries/unit_cards.toml`): what it is, which published cases it rests on, and what it assumes. A receipt names the row, and
  the reactions of a row are balanced again whenever the table loads. The shift beds book the shift, and no reactor can do something that its card does not say.
- **`forl refinery sulfur` stops one of the two sulfur trains.** The crude has to come down to 79.9% of the usual until the other train can take all hydrogen sulfide, and until then a flare burns the rest.
- **An hour can run on less crude, and the crude tower says how little is too little:** below 57% of the usual its trays weep, by a published law and a measured pressure drop, and the hour is refused (108).
- `UnitKind` has the plan's 25 kinds, and a `ConstraintPassport` gives a limit its owner, its evidence and an age. Nothing cites a passport yet.

## 128) A stressed set of seasons says when it tells nothing of natural ones (BD-148)

- **The new crate `forl-scenario` weighs a path exactly** under each of six kinds of hazard law, with repairs, gaps, censoring and planned replacements. 22 paths agree with a second program to 12 digits.
- **A set tilts one hazard family.** Two are refused (715), because two harmless tilts together leave next to no effective sample.
- **Every weighted estimate has its receipt,** and below a fifth of effective sample it speaks for the stressed law alone. Forty quiet seasons look like a perfect sample; their mean weight of 3.16 gives them away.
- **Two arms with different times at risk each need their own weights.** One weight for both is refused.

Erratum E-M1-14 lets the crate raise 715. It waits for the owner. No season runs on this yet.

## 129) A planted defect cannot become a real effect (BD-158.2)

- **Reviewers will be tested with planted defects,** and one of them that somebody approves must not reach a plant. `ProbeEffect` turns into nothing that could, and every one ends in an inert sink, approved or not.
- **`check()` knows a copy by its content,** whatever its card is called, whoever prepared it and whoever released it, and refuses it (401). From M1 on it releases nothing until it was given the register of all probes.
- **The push gate also tests a feature that only a test program asks for.** Until now it skipped such a program without a word.

The feature `full` of `forl-warrant` holds it. The daemon's exits, the export of policies and the study that counts the misses are still to come.

## 130) Three units told by their yields (BD-119)

- **A vector of yields closes to the last atom.** What one plant printed never adds up, so the atoms decide, and each run says how far every product came out from its yield.
- **A hydrocracker for gas oil foretells its hydrogen** 6.9% below what the plant took. Nobody told it.
- **A deasphalter and the extraction of lubricating oil** stand on ten printed runs. One run's split of the sulfur puts another oil's better half within 4 to 14%.
- **No yield is foretold.** Each vector is one run, and another oil is refused (106). None of the three is in FORL's refinery yet.

## 131) An alkylation unit told by its atoms (BD-119)

- **Each light olefin takes one isobutane.** With one number from the licensor's balance, the part of the propylene that leaves as propane, the unit foretells the isobutane it needs within 2.0% and the alkylate it makes within 1.2%.
- **A pilot plant agrees:** 208 kg of alkylate and 108 kg of isobutane for 100 kg of olefins, inside its printed ranges.
- **The plan's own vector for this unit counts volumes.** The plan doesn't say so. As weights a sixth of the feed would be gone.
- **The printed feed is 0.2% short of isobutane.** The unit has the loop that real ones have, and without it it is refused (105).

## 132) A visbreaker, and a misprint that the balance finds (BD-119)

- **The yields of one run in Cartagena foretell what gathers in the residue:** vanadium 2.1% above the page, nitrogen 0.8% and sulfur 0.2% below. Nickel is 18% off, and the page itself has lost 15% of it.
- **The page gives one oil 22,715 wt% of sulfur.** A tenth of that closes the balance, so FORL reads the tenth and keeps what was printed beside it.
- **The gas is assumed.** Its amount is printed and its make-up is not, so it is that of a laboratory's coker.

## 133) An isomerization unit that sits at equilibrium (BD-119)

- **Ten printed points of Sisak's refinery are the whole unit:** a straight line over the outlet temperature for each product of each reactor.
- **NASA's data find equilibrium in them.** The first reactor has come 96 to 97% of the way at every point. One point and that equilibrium foretell the other four within 0.3 points.
- **The heat fits too.** Pure normal pentane would warm the first reactor by 33 to 34 °C, and the page has 25 to 29 °C with a feed that held isomers already.
- **The methylpentanes are missing,** because the page doesn't part them from normal hexane.

## 134) An asphalt still that counts oxygen and not air (BD-119)

- **A run at 200 °C foretells one at 250 °C** once both are read by the oxygen that they used: within 1.7 °C of where the asphalt softens. By the air they are 9.7 °C apart.
- **A third still agrees and two don't.** Without a stirrer the asphalt hardens by 44% of what its oxygen says, and in a jet pump with a dip tube by 75%.
- **The yield kernel takes oxygen from air.** All oxygen of the water comes from it, and the asphalt gives the hydrogen.
- **The oil that the air carries off is left out,** so the asphalt loses 0.29 kg from 100 where stirred stills lost 0.5 to 1.

## 135) A polymerization unit that nobody has verified (BD-119)

- **The last of the eight kinds of unit that the plan keeps at level 0.** The plan has no number for it, so its card says that everything is unverified, and nothing of it can be turned.
- **How much it makes depends on one number:** polymer weighs what its olefins weighed, however long the chains get. 89% reacts, as in a pilot plant that made a heavier product.
- **The same olefins give 208 kg of gasoline from 100 kg by alkylation and 89 here,** because isobutane makes the rest.

## 136) What a planner knows of this refinery (BD-119)

- **FORL now has the table that a crude buyer works with:** every stream in two hours of the refinery, on Leona and with a fifth of Merey. It tells a crude between the two without running a tower.
- **Halfway between, it is at most 0.25% off,** and 8.23% with Leona's yields alone. What comes of the naphtha is the exception.
- **It can't see a lever.** With 15% less kerosene drawn, the planner counts on 7.07 t/h that aren't there. That gap is what a good manager can earn something with.
- **Each row of the unit cards says by what the unit really runs,** so it can be told where such a gap exists and where the vector is the unit itself.

## 137) No solver here is fast enough for the planner (BD-096)

- **A plan needs its answer in 100 ms, and the best solver that FORL may use takes 1.69 s.** That is the median over 365 planning problems of 500 rows by 1,500 columns, one for each day of a year.
- **Two of the three get every problem right:** `fsci-opt`'s interior-point method, and its simplex, which takes 5.47 s. `fmine-lp`'s PDLP gets 48 right.
- **So FORL has to write a solver of its own.** Bet BET-06 said that an existing one would do, and it's lost. BD-249 builds the dual simplex that the plan keeps ready for this case.
- **Every answer is held against an exact optimum** that a proof in fractions stands behind, so a solver can't pass by being nearly right.
- **The machine was busy during the run.** That doesn't change the verdict: the fastest of the 365 solves took 1.0 s.

## 138) What must reach its owner does, however much else asks (BD-158.3)

- **Stop-works, revoked grants and deadlines have a queue of their own.** It stands by deadline, and an item has no field for a value, so nothing can go before it for its worth.
- **Shown is not answered.** Only an answer whose record is durable takes an item off. Without one the item goes to the role on call at its deadline.
- **An overflow stops everything new** in its scope (411), a draft as well, and the items are taken in all the same.
- **No item is lost** when a commit is killed after any step of the log's order of writing. 46 planted faults were found, three of them only after a test was added.

Nothing runs it yet: the host of a season and the daemon have to show the items and check the fallbacks.

## 139) A recycle settles when no whole count repeats itself (BD-120)

- **A reactor makes whole molecules,** so three micromoles of hydrogen more can give three less, for ever. No guess repeats itself then, and the hour was refused.
- **`RecycleDrum` is the vessel that real plants have there.** It holds a stock and may stand off it by an allowance that its card names. The last difference stays in the drum, where the balance counts it.
- **A recycle is an amount over an interval.** After fifteen hours the next five minutes began with fifteen hours' worth of it. Now they begin with what comes back at the same rate.
- **The flash drum and the streams do less work for the same digits.** On the speed spike's plant the best of five runs went from 2.63 to 1.97 s.

## 140) A season's moves pass the real site's 16 steps (BD-158.1)

- **`check_gym()` runs the same function as `check()`.** One private trait names everything in which the two differ, such as who signs and who may release.
- **Neither entrance takes the other's intent** (309), even with a person's valid token.
- **No move of a season touches a safety system** (401), and no agent can play the person who releases a card.
- **The real site's answers are the same as before,** letter for letter, in two sets of 20,000 random cases.

## 141) A refusal tells its reader nothing that they may not know (BD-158.4)

- **Every check has two outputs.** The full receipt goes to the host's log first, and the caller gets the failures whose records they may inspect. All the rest is one 301 with the same words in every world.
- **That 301 is there when nothing failed too,** because its absence would tell.
- **The answer leaves on the next whole beat,** however long the check took.
- **12,000 pairs of worlds** that differ only in what the caller may not see give the same bytes at the same moment.

The crate stands at 4,966 of its 5,000 lines. Its next slice needs a higher limit, which only the owner can set.

## 142) Nothing that a season makes is authority at the real site (BD-158)

- **28 pieces of code must not compile,** for 14 types of a season, each beside one that must. `forl-vv` holds them, because the two crates may not know each other.
- **One day runs through all parts in both lanes:** a change passes, a copy of a planted defect stops, an overflow stops everything new, and somebody stops the unit.
- **Three ways from a season to authority were planted in a copy of the tree,** and exactly the right tests fail for each.

The gate G-WAR-01 gets its record when the bead is closed.

## 143) A number of one test method is never taken for another's (BD-354, BD-360)

- **A specification is written against a method.** What D5191 reports is not the equilibrium vapour pressure, and the index of D4737 is no cetane number. A number now comes out only for somebody who names standard, edition and quantity, and everything else is refused (113).
- **`forl-lab` foretells what four methods would report.** D5191 comes within EPA's limits for four pure liquids. D4737 gives both registered answers, and the indices that an American laboratory printed for three oils.
- **The index is no cetane number in practice either.** Against engines it was 3.9 and 5.4 too low for two oils and 2.8 and 2.1 too high for the diesels of Leona and Merey.
- **A prediction counts only if it was sealed before the result was there** (510). The book of seals grows at its end, so an early time on a receipt helps nobody.
- **The gate G-XT-03 blends through the movement ledger** and finds each of five laboratories that are wrong in one place.

The editions are fixtures until the owner has said which ones count (OPEN-OWN-04).

## 144) Even 30 refinery-years in an hour of one core are not safe (BD-094)

- **The plan wants 300.** Two runs of a whole year gave 17.5 and 22.2 with everything wired together: 180 components, 20 units, a recycle, 60 tanks and a log on a real disk.
- **The log is the slower half.** Its flushes took 59 and 43% of the time, on a disk that many projects share. Computing alone would give 38 to 41.
- **64 forks of a month took 7.4 and 10.0 s** where the plan allows 5.
- **One round of making it faster is behind these numbers.** Below 30 the plan falls back to a coarser world. A run of half a day decides that, and it hasn't been made.

## 145) The last second to act was too late for large boilers (RC-70)

- **`forl refinery trip --size 4000` named 119 s, and 92 is right.** The program took for granted that steam users who give up in time end above the limit. With large boilers the pressure can settle just below it.
- **The second calculation shared the mistake,** so the two agreed. Now each looks for the last second in its own way.
- **Nothing changes at half, once and twice the borrowed size,** which are what the documentation quotes.

## 146) Every move of oil is written down once (BD-123.2)

- **The ledger moves the oil itself.** It works on a copy of the tank farm and publishes it when the move is written. So the amount on paper is the one that left and arrived.
- **Oil that leaves the site needs a ticket,** a measurement, two parties and a person's act. Oil that stays inside has no field for any of that.
- **A cargo has ten numbers.** The plan's example gives 98,855 barrels gross, 98,361 net and 13,292 t. Without the operator's licensed table none of them has custody grade, and the ledger says so (209).
- **After two dozen random runs** with 4,302 moves every tank closes atom by atom from the ledger alone, and each of 2,350 flipped bytes broke the chain.

The ledger lives in memory, because no durable format may freeze yet.

## 147) The books follow the tanks, and the month is the first to keep them (BD-125, BD-123.2)

- **Nobody writes a movement for the books by hand any more.** They read the tank farm's ledger, each entry once. Only oil that crossed the border of the site has a price.
- **Ten months of the refinery's diesel have 7,531 movements and 403 cargos,** 5,570,369 barrels at 60 °F. Each tank's mass in the books is the farm's to the last femtogram.
- **What the month decides and what it earns stay the same to the last digit.**
- **The meter is modelled.** It reads what left the tank, so a ticket can't find the tank's gauge wrong yet.

Erratum E-M1-18 lets `forl-arena` know `forl-claim` and `forl-qty`. It waits for the owner.

## 148) The website's engine builds from its lock file again

- **The push gate doesn't look at lock files outside the workspace,** so two changes of dependencies left `web/engine/Cargo.lock` behind. cargo's own update brings it back and moves no other version.
- **The browser build was not tried,** because the build host lacks that target.

## 149) The crude is washed before it is distilled (BD-112.1)

- **The crude went past a desalter that did nothing.** Now water takes most of its salt away, 8.6 kg/h of which 0.21 stay, and 0.2% of water goes on into the tower.
- **Washing costs heat.** The brine carries 5.0 MW out of the plant, so the crude reaches its heater at 234 °C instead of 240, and the power left over falls from 6.7 to 5.3 MW.
- **Nothing is foretold.** The water and the removal are those of one refinery in Southeast Asia. Salt measured before and behind a desalter on several days is still missing.

## 150) The flare keeps the federal rule only with natural gas (BD-118.1)

- **`forl refinery sulfur` holds the flare against 40 CFR 63.670.** The acid gas of a stopped sulfur train has 587 Btu in a cubic foot. The steam that always cools the tip leaves 257, and the rule asks for 270. So 9 kg/h of natural gas burn along.
- **The rule parts the runs of a real flare.** In Detroit in 2010 the nine runs that kept the limit burned 96.7% or more of the refinery's own gas, and the four others 95.2% or less.
- **The limit is no promise.** With 60% propylene in the gas all ten runs kept it, and four of them burned only 91.5 to 93.7%.
- **What nobody watched is unknown** and never counts as kept. How much this tip burns without smoke is printed nowhere, so the verdict on smoke stays unknown.

Erratum E-M1-19 lets `forl-archetype` know `forl-rulebook`. It waits for the owner.

## 151) The hydrogen plant's tubes have a limit (BD-117.1)

- **Their steel holds them back.** Plain HP40 bears the stress in these walls for 100,000 hours up to 863 °C, and they have 840. A hotter wall is refused (110).
- **Too little steam lays down carbon.** By the law of rest 0.84 for each carbon in the feed is the least. Real furnaces use far more, so the law alone doesn't say how much is wise.
- **Not counted:** the niobium and titanium of the real steel, and the bending, the weight and the starts and stops of a tube.

## 152) Meters that disagree are brought to agree (BD-176.1)

- **`forl-recon` is the engine of `franken_mining`,** at one revision. `registries/lifts.toml` has every change that was made to it, and a test takes the changes back and compares the digest. Mining's own tests run here too.
- **Both printed examples come out.** Trucks 988,909 t, mill 961,136, stockpile 27,773. Two causes that the meters cannot tell apart are refused (205).
- **No fixed size.** Mining stops at 128 measurements. Here a problem brings a budget of multiplications, and a larger one is refused before it is solved (903).
- **Nothing of the refinery uses it yet.** Reconciling its streams is BD-176.

The factorization, two dependencies and five codes differ from the plan. Erratum E-M1-22 waits for the owner.

## 153) A reader is held to a claim's rights, and a count over walled claims leaks nothing (BD-048)

- [`rights.rs`](crates/forl-claim/src/rights.rs) in forl-claim: a `Viewer` reads a claim only if it holds every tenant and wall that went into it. Everybody
  else gets 301 `info_wall`, with the same words for all.
- A question to a `Population` of claims is answered from those that the reader may see, and no other is looked at. A count over everybody has the rights
  of every claim that was asked, those that said no included.
- A market factor fitted to prices of the EIA stays internal (§49.3 rule 6, DR-08): `SourceCatalog::market_factor` in
  [`forl-src`](crates/forl-src/src/rights.rs). Until now nothing in the code said so.
- 10,000 random histories over all seven edges lose no right on the way. [`bd_048_rights_propagation.sh`](scripts/e2e/bd_048_rights_propagation.sh) runs
  the planted leaks and the honest controls.

## 154) A source is fetched under its row, its grant and its terms (BD-062)

- **`forl_ingest::fetch` asks a publisher itself, and says no before it asks anybody.** It wants a declared budget (919), a job that was written for the
  loaded catalogue (915), a grant for the source (508), an address on a host that the source's row names, and the key in the key store (506).
- **The terms come first.** If the publisher's terms page is no longer the one that the source was classified by, the fetch is refused (514) and the data is
  never asked for.
- **A mirror answers when the publisher turns programs away,** and its own terms join the payload's label. A passing fault is asked again within the job's
  attempts and time. Every request stands in the log that comes back, also after a refusal.
- **A key stands in the address of one request and nowhere else.** Receipts, logs and errors have `{key}` in its place.
- **FORL links no HTTP or TLS crate for it.** The transport is the machine's `curl`, and redirects are not followed.
- `canonical_digest` is the same for the same rows in any order. `IngestSchedule` holds when a source is expected next (BD-316 will watch it).
- A test looks through this repository for archived bytes of a source that is not of tier A, and finds none. It compares whole files and sees no excerpts.
- `scripts/e2e/bd_062_ingest_framework.sh OUT` runs all of it against a server on the same machine, with made-up tables. No publisher was asked for
  anything yet, no family's parser is here, and the end of a job's wall time has no refusal code of its own.

## 155) A read finds the release that was current, and not the file that came last (BD-062)

A review found seven reads in `forl-ingest` that gave a wrong answer. Each has a test now.

- **Releases stand in the order in which they came out.** A March file that is fetched after April's no longer counts as the newest. A file under embargo is not read before its lift, even if FORL held it early.
- **A publisher that goes back to an earlier file is believed.** The same bytes can be released twice, and the last release of them counts. Fetching an archived file again is no release.
- **The publisher's own file stands before a mirror's of the same release,** whichever came first.
- **Several tables of one source have a line of releases each.** The parser's name tells them apart.
- **A table whose columns changed places is refused (902),** and a fetch that does not say by which terms page its source is classified is refused before anybody is asked.

No durable format changes. The ledger works all of this out from the captures that it holds.


## 156) A log of several files, and a writer that is a job with a budget (BD-034.1)

The bead asks for both, and neither was there.

- **Segments:** `Journal::rotate` ends the file that is written and begins another. The records stay one chain with the same head and MMR root. `open` works out each file's header from the records before it and compares. A file cut short in the middle of a log is damage, and one that is missing between two others is a missing input.
- **The writer as a job:** `write_job` runs it in `StoreRegion`. A job without a budget does not start (919). A commit that does not fit into the job's disk quota is refused before a byte is written (903). A cancellation at any step of a commit leaves the record whole or absent.

Nothing rotates by itself, because the plan gives no size for a segment. If the last files of a log are missing, only a published checkpoint shows it. `Journal`'s own functions still work without a job, and no caller uses `write_job` yet except the store's example program and its tests.

## 157) What fresh readers found in the clock, the store and the rights (BD-060, BD-034.1, BD-035)

Somebody who had not written these crates read each against its bead's criteria.

- **Rights:** every input of a public product needs a use grant for redistribution, and the code had left that clause out. A release now names its grants and its inputs, and a source without one refuses 508. Nothing had gone out through this function.
- **Store:** zeros at the end of a log may be one unfinished record or several lost ones. Only a published checkpoint tells them apart. The contract says so now and a test shows both cases; the store behaves as before.
- **Clock:** the order of 960 events from up to 8 threads is held to a written digest, where it was compared with itself only.

There is still no registry of grants: the caller brings them.


## 158) The catalogue decides about the use of a source (BD-035)

A source whose terms nobody has verified may only be captured into quarantine. The decision looked at the grants and not at the source's row, so a grant that somebody wrote for such a source would have opened it, and ingest would have stored its bytes for analysis. There are no grants on file yet, so this never happened.

- **The rule:** `SourceCatalog::decide` asks the row first, and ingest asks it for every fetch, retention and analysis. While the terms are unverified, only quarantine capture counts.
- **The script:** `bd_035_rights.sh` only ran the tests. It now asks a program 33 questions about rows of the real catalogue, each in its own process, and holds the refusal and the exit code against the plan.

There is still no register of grants: the caller brings them, and the script's grants are made up.

## 159) 300 years of civil periods, there and back (BD-291)

- **A test takes all 9,900 periods of the three calendars to their two ends and back,** 150 years to either side of the world's epoch. The expected instants come from Python's calendar and the system's tz database, so the clock is not its own witness.
- **The same judge has to find ten planted faults.** Some of them shift both ways alike, pass every round trip and show only against the expected instants.
- **`scripts/e2e/bd_291_time_gate.sh` writes the record of the run for `G-TIME-01`.**

## 160) Which published rule governs a refinery on a day, as it was known then (BD-139.1)

- **`forl-rulebook`'s `gazette` answers for one subject, one day and one moment of decision.** `edition_at` names the edition that governs a parameter, and `obligations_at` lists what binds the subject.
- **`packs/us-2026.json` holds 51 dated editions:** the summer vapour pressure limits with the EPA's fifteen letters of 2026, the shipping waiver, the clean fuel credit before and after the law of July 2025, and FERC's index from July 2026. Each names its publication, its paragraph, and who read it there.
- **Nobody learns a rule before it was announced.** Who asks earlier gets the rule of that time. Who names a later edition outright is refused with 510.
- **Waivers, stays, vacaturs and exemptions are dated acts of their own.** No edition is rewritten, and a decision of an earlier day keeps its answer.
- **The ceiling of a pipeline's rate follows the index each 1 July.** A year without an index is refused.
- **Worlds beyond today can have made-up rule changes,** which say that they are made up.

Three things are second-hand and say so: FERC's index, the text of the shipping law, and the shipping waiver's first 150 days. The credit's yearly adjustment, diesel and the numbers of ASTM D4814 are not in the pack.

## 161) A refiner's fuel obligation is kept as an account, by the law of each year (BD-139.2)

- **`packs/rfs-2025-2027.json` has the percentages as dated editions.** A rule of 1 April 2026 cut a standard of 2025 after that year was over. Who asks in December 2025 gets 0.81 %, and who asks a year later gets 0.71 %.
- **`RfsAccount` opens a year, retires RINs and closes it.** A RIN serves only what its code allows, at most a fifth may be from the year before, and a category may be short once. A step that is refused changes nothing.
- **The cheapest purchase carries its proof,** and may use the EPA's waiver credits in a year that has them.
- **Buyers' share of the cost is added to a price once.** The price says whether it holds it already.
- **The refinery's month and the made-up world read the same pack.** `rfs` no longer has a small rulebook of its own.

Waiver credits inside the account, exemptions for small refineries and the validity of a RIN are not there yet. The share that buyers bear is the user's number.

## 162) What a refinery has agreed with others is a file, and is priced exactly (BD-138.1)

- **The new crate `forl-contract` holds ten kinds of contract in six families** as `forl.contract.v1`. One table says what each family has to have and what it cannot have.
- **A missing term, and a term of another family, is refused with 821 and named.** A test takes every needed field out of every contract, one at a time.
- **Title and risk are two things.** Every leg says when title passes and where the risk does, and a contract that contradicts its Incoterm is refused.
- **Five formulas price a cargo in exact fractions.** A day of which nobody has heard is never taken for a holiday, and only the invoice is rounded.
- **A choice has a premium,** worked out in worlds in which its holder knows something and no more.
- **Every sale says when it is paid,** so what a plant has to lay out can be read off.

Netbacks, nominations, obligations and eligibility come with BD-138.2, BD-138.3 and BD-138. The bands of the premia are not fitted to anything.

## Representative commits

- [`d9b2636`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d9b2636f20dd5d55b7abd3f12fab70e5593848a0):
  the first public commit. It imports the assembled plan, the plan sources and generators, the 633-bead `br` graph,
  the conversion tooling, the round logs, the reviews and the research. Everything above happened before this commit
  and is recorded in the files it adds.
- [`5328cd3`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/5328cd39fbcabf1f06f1c37a7299b3403cc9344b): the X2 cross-model review. It applies 660 verified findings to 456 issues, adds 92 blocking
  edges, applies 22 plan errata and regenerates the plan.
- [`5b777fd`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/5b777fd9c509083a95aaff1d468e10c828104327): the WK0 archive tooling and the EP 724 capture (BD-003).
- [`8c731d3`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/8c731d3131e2f8a322b0c9599025169224894f49) and
  [`1c8d45d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/1c8d45d65bbc5b942327da21cf9839f5a518970b): the GHGRP and CEC capture tools.
- [`d0ab11c`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d0ab11c52f811d43c0b8b1795228da9d2af004b0):
  the owner-ruling registry, the generated owner packet and the Day-1 checker (BD-001).
- [`7c884c1`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/7c884c1b27207aff98988213390a5ee1ed6caa36): the BD-014 forecast-ledger
  evidence, the OpenSSL signature-algorithm finding and the local-path fix.
- [`dc888c4`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/dc888c4d3850a11d4989b4be234246e4b770f6b9): the 2023 NEI archive
  (BD-007).
- [`9feabb5`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9feabb5f47f9188e94cfa1a6650f7ac5630f8122): Commit 1, the Rust
  workspace skeleton, the `xtask` lints and the week-1 receipt tooling (BD-021).
- [`f861797`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/f861797f268bb7a8aaca8ad2a8b38c0a7082f5e1): the registry-lock ADR drafts,
  the premise-attribution records and their check (BD-020).
- [`ff38fba`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/ff38fbadc3b9cafb2f8afefc7694dac38e96f869): the no-git volume scan fix that the x86-64
  week-1 receipt was built from (BD-021).
- [`a024419`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/a024419079f9b76fe0baa5d6137488f49f5b8869) and [`e46471f`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/e46471f7fbd5d315d11ca69cc555d74358a1e77a): the CSB crawler (BD-009) and its retry fix.
- [`3e0dc35`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3e0dc3584017a23aafe7bc33a01cbc917eab20b7) and
  [`3f96a5c`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3f96a5cc2810a6b3365552b200c4cf115caf1566): the first public forecast registrations, then their
  index and admission envelopes (BD-015).
- [`2ee8d08`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/2ee8d08b7197b2305c8f77b0de1440f21acd05ec): the watch list,
  the human budget, and the counsel and pilot packets (BD-019, BD-018, BD-342, BD-016).
- [`90d1d1e`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/90d1d1ee6c63f2945f3025b77d4cc6e0c924e26a): the public TSA
  certificates, so the forecast receipts verify from a clone.
- [`b1e5b07`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/b1e5b07280fb6b301cb95dc3cdd833fd9e571e9f): the close-reason lint (BD-022) and the
  crate registry with the dependency lint (BD-023).
- [`fa702b6`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/fa702b60e0a72077c1d175422904b53770a5931d) and [`3da6e48`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3da6e48aa6d153f945b4ec8d4e11e6c79180cd69): the merge of the parallel substrate stream, then fmt, the clippy fixes, the §60.3 erratum E-WK0-01 and the week-1 receipt workflow.
- [`59b25cb`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/59b25cbb55a43480e4b9fe5a7ab6693570916e90): the FrankenSim leaf-closure receipt
  tooling, its planted-manifest fixtures and the two-ISA dispatch workflow (BD-028).
- [`b217f97`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/b217f97aa0471948b569192f7b7148c7a9631726): the bounded hydrotreater, and
  the stream's own §60.3 erratum E-M1-01 (`forl-unitops → forl-basis`) with its registry, plan and lockfile changes.
- [`3734de3`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3734de33e35ea333f63bd8376620f4ef1417cbfc): `xtask check-deps`,
  `deny.toml`, the FE-17 allow-list and the 41 BD-025 fixture workspaces.
- [`6985dfd`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/6985dfd646fa367eae674337d4c8ff19499cb226): `registries/milestones.toml`,
  `xtask lint milestone`, the workspace-lint roster with `lint --list`, `lint all` and the G-WS-01 `GateRunRef`, and the
  31 BD-024 fixture workspaces (BD-024).
- [`c7b7422`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/c7b7422b3da8e8cbcfcdd065abf38f98458bfd24): `forl-registry`'s
  typed parsers, the compiled Day-1 owner-ruling lint, `xtask lint registries` and the BD-032 fixtures. Its acceptance
  tests moved to `xtask/tests/` in [`66f2450`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/66f24500b6c627e237a850b6536cf20e69e47e2c) (BD-032).
- [`51dcd30`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/51dcd309c00df26aa3cae8f6c7aa5443e31c9a30): the
  parallel stream's `forl-flowsheet` executor (BD-120 slice), then
  [`7eeeff8`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/7eeeff86dfffda7b833774e8e9d8c507190dde36) and
  [`522829d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/522829ddf2639d9e0083df9e21b00c7fd94335a9), the
  three fixes that let the network code compile, and the first passing workspace run.
- [`9b000a8`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9b000a8b5dcbfd1368eed85f97c7a0206d3f4eef):
  `forl-store`'s registry file loader (BD-034.2, partial).
- [`21c4b04`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/21c4b04e4ff7479915b349f4ecef1e3f18b3fd38):
  `forl-src`'s rights layer and affirmative use grants (BD-035, partial).
- [`eef26b6`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/eef26b66c05ad7780ac93d6a62c41758fa8337e0): `registries/sources.toml`, its importer, the `Sources`
  schema and `SourceCatalog` (BD-035, partial).
- [`7eb7b17`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/7eb7b17814e98fa38ff0489ea464027a4a8dd117) and [`e522da5`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/e522da53e2ca5fb2cdd724ec5f48524546564759):
  the merge of the parallel stream's sulfur-recovery commits and their rustfmt.
- [`4451c50`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/4451c505b6d33cf6774e4fd7ba82ea54a93ed73f) and [`d2e2588`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d2e25885490a285cf4edcc26020d3c600a0ab1fc): the WK0 archive types and the
  quarantine-capture defaults (BD-035, partial).
- [`c2f33a7`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/c2f33a7f211cb1bf9964c00ae199220abfffae20), [`3d39b54`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/3d39b548335d16cbf4cf75b0f11e37f89ae05ca6), [`613c799`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/613c7998a1ab276e391954333fe0571a01ce8bf4) and [`e9ae734`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/e9ae7345b47e3973bbbd14959504253c85804b33):
  the parser-token parity test, source vintages in `forl-store` and through the catalogue, and the migration lock with
  its 304 rows (BD-034.2 and BD-035, partial).
- [`87fb35d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/87fb35dee46a65f517c6fab01af3c7207c48eb03): the merge of the parallel stream's
  sulfur-treatment and fuel-utility commits, first built and run in the gate for `e9ae734`.
- [`ac5f42c`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/ac5f42cc7fdddf974a815b4b6c53195098f89055): the projection layer's in-memory index, rebuild parity and the read-after-commit
  watermark (BD-034.2, partial).
- [`540b3bc`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/540b3bc77be0a276668f382f90e8a93339ab1210) and [`ddee3ed`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/ddee3eda97be13a1dd55fd8ac5daba34b5996cd5): `xtask lint refusals` (INV-OWN-07), the
  material crates' §60.9 rows, `forl-store`'s stated refusal triple and the registry rules (BD-031, partial).
- [`9e7762d`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/9e7762d5b9a7b36d10d4bd4d6c277368eeb1b1ac): the §41.8 refusal payload types, strict JSON without serde and typed-error conversion
  (BD-031, partial).
- [`d283d90`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/d283d90c362092b3a38294124a8110334cabe36d): `lint registries` reads through `forl-store`'s loader; a missing file is the store's
  registered 506 (BD-034.2, BD-032).
- [`65534ce`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/65534cecb2d1a3fd785e1be81c7500b83b11cc9c): the §60.9 P1 rows, the named subcases and row 112's remedy in the refusal
  catalogue (BD-031, partial).
- [`c03c704`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/c03c70413057d2b7ad817b9275e35cc155c8d583): `lint registries` joins the lint roster outside G-WS-01, with a `--inputs`
  passthrough (BD-032).

## Notes for agents

- **Start with the beads, not the plan:** `br ready --json`, then `br show <id> --json`. Each bead is meant to be
  complete on its own.
- **To change the plan, edit `planning/plan_parts/*`, never the assembled file.** Then regenerate and check, in this
  order: `gen.py`, `check_beads.py`, `check_gates.py`, `assemble.py`, `export_beads.py` and `check_br.py`.
- **Change beads only with `br`,** using optimistic writes (`--if-unchanged <updated_at>`).
- **Close a bead only by the README's "Closing a bead" procedure.** Write the close-time receipt first, then a reason
  carrying `record:`, `test:` or `check:`, `blake3:` and `receipt:blake3:`. `xtask lint close-reasons` must exit 0. Run it
  on an rch worker: the repository's GitHub workflows are disabled, and FORL never uses GitHub-hosted runners.
- **Split epics:** a bead that blocks on a split epic must also block on its last child (check G7).
- **Adding a dependency:** run `xtask check-deps`. A non-FrankenSuite crate that a production manifest names needs a
  row in `registries/deps_allowlist.toml` with an exact `=` pin and a reason. A banned crate or feature
  (`deny.toml`) fails at any depth, under any rename, and `chrono` or `time` may enter only through a foundation
  that has a `[[time_foundation]]` row.
- **Adding a crate, a feature or a late edge:** schedule it in `registries/milestones.toml` at the milestone §60.4
  gives, keep `registries/crates.toml` in step, and run `xtask lint milestone --build`. Before a merge, `xtask lint all
  --gate G-WS-01` runs every lint online at the current milestone (`xtask lint --list` shows which those are).
- **Ask the gate before pushing:** `scripts/gate/prepush.sh COMMIT` (section 63). On 2026-12-01, 14 commits reached `main` uncompiled, and it did not
  build from `3e92db6` to `522829d` (section 28). `cargo fmt --check` passed on a test file rustc could not parse,
  so a clean fmt run is no syntax check.
- **Editing `registries/refusals.toml` or `aliases.toml`:** two parsers read them, forl-types' generator and
  `forl-registry`. Run `scripts/registry/generate_refusals.py` (then `--check`) and `xtask lint registries`; in section
  34 the generator accepted a `HumanAct` row that `forl-registry` refused.
- **No durable schema can freeze yet.** `Journal::freeze_schema` refuses 304 `freeze_without_ruling` until OPEN-OWN-18
  and OPEN-R1-04 are `Ruled` with their ADRs in `registries/owner_rulings.toml`. Records under a provisional schema
  keep appending, so fixture work is not blocked.
- **Builds go through rch.** The cargo shim is fail-closed. Workers get no `.git`, so pass `FORL_SOURCE_COMMIT` and
  check the receipt's source digest against the commit locally.
- **An OPEN-OWN-15 ruling** needs `adr_blake3` on its row and a `Confirms:` line in its ADR (see
  `evidence/BD-020/NOTES.md`).
- **Forecast registrations are write-once.**
  - Correct one with a new registration that names it in `replaces`; never edit a body or a token.
  - Freeze a question, with its pinned cutoff, before building its drafts.
  - Stamp every registration with both TSAs, push it, then `index` and `admit` it.
  - Run `wk0_registrations.py terms` before each round: a changed resolver terms page refuses with 514 until the source
    is re-classified.
- **Binding rulings** live in `planning/beads_conversion/logs/*_rulings_*.md` and `P1_lead_decisions.md`. Later rounds
  never contradict earlier rulings.
