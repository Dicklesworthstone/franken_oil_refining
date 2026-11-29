# Stage 2 log · G01 (WP-WK0-01, WP-WK0-03, PLAN-FORL, PHASE-*)

Elaborator G01. Every bead change was made with the `br` CLI (`RUST_LOG=error`, `--lock-timeout 60000`) from the project
root. Descriptions are in `planning/beads_conversion/desc_r1/`; acceptance fields were set with `extract_ac.py`. No file
was deleted, no git was used, no plan file was edited, and `.beads/` was never touched directly. People appear by role only.
Work was split across forks of this elaborator (A: BD-001, 342, 016–020; B: BD-002–007; C (done by G01 itself): BD-008–012
and the BD-008 split; D: BD-289, 013, 014, 015, 280; E1: PLAN-FORL; E2: phase and WP epics).

## Beads (plan order)

| BD id | br id | non-empty lines | children created | structural changes |
|---|---|---|---|---|
| BD-001 | forl-own-qh0 | 241 | 0 | none |
| BD-002 | forl-arcstore-bua | 174 | 0 | none |
| BD-003 | forl-a-ep724-9kk | 220 | 0 | none (calendar-bound: EP 724 capture before 2026-12-31; arm 00a target 2026-12-20) |
| BD-004 | forl-a-icr-xm5 | 196 | 0 | none |
| BD-005 | forl-a-ghgrp-hgn | 191 | 0 | none |
| BD-006 | forl-a-tri-q91 | 155 | 0 | none |
| BD-007 | forl-a-nei-7d3 | 169 | 0 | none |
| BD-008 | forl-a-hifld-b34 | 166 | 2 (BD-008.1, BD-008.2) | split: two distinct capture protocols (GEO-02 DataLumos; EIA-25 Atlas mirror discovery). BD-008 stays a `task` and becomes the integration step (single WK0-05 snapshot row, manifest reconciliation, terms and rights links, `SOURCE_GONE` accounting). Added blocking edges BD-008 → BD-008.1 and BD-008 → BD-008.2. Children are parent-child of WP-WK0-01 (not of BD-008). No plan dependency removed or redirected. `br dep cycles` = 0 |
| BD-008.1 | forl-a-hifld-1-heqf | 166 | — | new child: GEO-02 HIFLD Aug-2025 DataLumos capture (415-layer inventory, schemas, three petroleum families, budgeted optional layers, Brown Globus and HIFLD Next mirror records). Labels phase:WK0, wp:WP-WK0-01, crate:xtask, exempt:archive, log:archive |
| BD-008.2 | forl-a-hifld-2-rhhm | 147 | — | new child: EIA-25 Energy Atlas FeatureServer probe and ArcGIS Online mirror discovery, freeze, eligibility and exclusion records. Same labels |
| BD-009 | forl-a-csb-dkv | 142 | 0 | none |
| BD-010 | forl-a-doe-uyg | 134 | 0 | none |
| BD-011 | forl-a-cec-xwb | 146 | 0 | none |
| BD-012 | forl-a-ca-qv8 | 163 | 0 | none (not split: "ARCHIVE pattern per source"; each of CA-03, CA-26, ASY-12, ASY-15 has its own subsection, URL, route, rights row and licence class) |
| BD-289 | forl-arcdur-vm6 | 282 | 0 | none |
| BD-013 | forl-snap00-5yf | 353 | 0 | none |
| BD-342 | forl-counselterms-9ri | 163 | 0 | none |
| BD-014 | forl-fcst0-27e | 257 | 0 | none |
| BD-015 | forl-fcst-reg-fiu | 307 | 0 | none |
| BD-016 | forl-pilot-uvj | 147 | 0 | none |
| BD-017 | forl-revrec-wtc | 135 | 0 | none |
| BD-018 | forl-hbudget-wiz | 147 | 0 | none |
| BD-019 | forl-watch-nkw | 130 | 0 | none |
| BD-020 | forl-lockadr-jwd | 173 | 0 | none |
| BD-280 | forl-wk0exit-iek | 320 | 0 | none |

Totals: 23 plan beads elaborated, 2 children created (BD-008.1, BD-008.2). No test bead (`.t1`) was added. Each WP already
has a bead that runs its gate end to end: BD-013 records G-DATA-SNAP-00 (arm 00a) over all ten corpora, and BD-280 runs the
WK0 exit over the §70.17 inventory. The WP-level end-to-end scenarios are assigned to these beads' scripts.

## Epics

| id | br id | non-empty lines | structural changes |
|---|---|---|---|
| PLAN-FORL | forl-program-11g | 851 | none (description and acceptance replaced; `br lint` clean) |
| WP-WK0-01 | forl-wp-wk0-01-r6m | 244 | none (description and acceptance replaced) |
| WP-WK0-03 | forl-wp-wk0-03-d6h | 129 | none; scenario uses BD-280's `scripts/e2e/bd_280_wk0_exit.sh` |
| PHASE-WK0 | forl-phase-wk0-31g | 138 | none |
| PHASE-M0 | forl-phase-m0-cj3 | 152 | none |
| PHASE-M1 | forl-phase-m1-32p | 175 | none |
| PHASE-M2 | forl-phase-m2-mx8 | 140 | none |
| PHASE-M2-PILOT | forl-phase-m2-pilot-7sq | 137 | none |
| PHASE-M2-PUBLIC | forl-phase-m2-public-pgc | 127 | none |
| PHASE-M3 | forl-phase-m3-g7n | 138 | none |
| PHASE-M4 | forl-phase-m4-xph | 131 | none |
| PHASE-M5 | forl-phase-m5-erk | 126 | none |
| PHASE-M6 | forl-phase-m6-5jr | 114 | none |

All epics use the brief's epic headings (`# <id> · <name>`, Purpose, How the beads fit together, Shared background,
Success Criteria, WP-level end-to-end scenario, Provenance). The phase epics carry the brief's phase content as `###`
subsections: exit criteria verbatim from the exit bead, work packages, critical path (derived from the bead graph), and
owner rulings with their fail-closed defaults. `extract_ac.py` needs an `## Acceptance Criteria` heading, which the
epic template does not have. Each epic's acceptance field is therefore set from its Success Criteria checklist. `br lint`
is clean on all twelve, and `br dep cycles` = 0. No epic titles, edges or types were changed.

## Plan inconsistencies (reported, not fixed; quoted)

1. **Which snapshot captures the ASY-12 terms page.** §49.8 says "`ASY-12` is internal until its `tu` clears from the
   terms page captured with WK0-10", and Appendix I says "DOE SPR `SRC:ASY-12` first because Layer A and the CVC rest on it
   (WK0-10 already captures it)". But §49.7's table puts ASY-12 in the row with WK0 # 9 ("StatCan terminated legacy
   tables; ECCC 2021 oil database; DOE SPR assays; COA | `CA-03`, `CA-26`, `ASY-12`, `ASY-15`"), and §48.17 assigns
   **WK0-10** to "STB | consolidated EP 724 spreadsheet ends **2026-12-31**". Handled: BD-012 captures the ASY-12 bytes and
   terms page under WK0-09, and BD-003 keeps WK0-10 for EP 724. Snapshot ids follow §49.7's WK0 # column, which §48.17
   confirms.
2. **What "corpus N" refers to.** §48.8 calls TRI "**WK0 corpus 3**" (WK0 # column), and §49.7 Timing says "corpus 10's
   deadline" for EP 724 (WK0 # 10). But §72.7's BD-011 cell says "ARCHIVE pattern on §49.7 corpus 3: the historical weekly
   workbook" (CEC, which is Order 3 and WK0 # 8). Handled: every capture description gives both the snapshot id (WK0-nn) and
   the §49.7 Order. BD-011 is WK0-08.
3. **`published` is not a stamp field.** §72.7's BD-010 cell says "each SitRep keeps its issue timestamp as `published` in
   its stamp", but `QuadTemporalStamp` (§9.1, §57.4: "`axis`, `valid: (T, T)`, `collected: Option<T>`, …") has no
   `published` field. Handled: BD-010 records `published` (the issue timestamp as printed, or a date interval when only a
   date is printed) in the per-object manifest record, so it is content-addressed. The mapping onto the stamp is an open
   question.
4. **The close-verification chain does not yet exist when the day-one capture roots close.** §72.2 rule 3 says "run
   `cargo test -p <crate> --test bd_nnn` … Archive, human and other non-Rust closes cite the named evidence check … BD-022
   verifies the test or evidence check and its digest at the close commit". The WK0 capture roots have no edge to BD-021
   (workspace) or BD-022, so neither `xtask` nor the BD-022 verifier exists when they close. Handled: every capture bead
   names a standalone, pinned evidence check (manifest re-hash) that runs before the crates exist. Its digest is
   re-verified by `cargo test -p xtask --test bd_nnn` once `xtask` exists. Fork A flagged the same issue for the day-one
   checkers in BD-001, BD-020 and others.
5. **The ICR extraction runs in `xtask` but BD-004 has no edge to it.** §49.7 row 6 requires "a deterministic WK0
   extraction to canonical UTF-8 CSV (R2)" run by `xtask archive`. BD-004 is a day-one root with no blocking edge to
   BD-021. Handled: BD-004 runs the same pinned extractor standalone, records the CSV digests, and `xtask archive` later
   reproduces them. No edge was added.
6. **"Independent devices" or "different media".** BD-002's cell says "the durable copies (00b) go to two independent
   devices (one off-site; …)", while §49.7, §70.3 and §70.16 OPEN-DEL-02 say "two independent operator-owned durable copies
   on different media, one off-site". Handled: BD-002 and BD-289 require both: independent devices on different media, one
   off-site, neither on scratch.
7. **`archive_snapshots.toml` ownership.** §60.7 gives `registries/archive_snapshots.toml` to BD-002, but the capture
   beads write their `ArchiveSnapshot` rows and have no blocking edge to BD-002. Handled: the captures append rows in the
   §49.7 shape (capture "never waits on a decision or the store ruling", FU-20), and BD-002 owns the file schema and
   runbook. No edge was added, because an edge would make capture wait on the store ruling.
8. **One snapshot, many files (GHGRP).** The §49.7 `ArchiveSnapshot` carries one `manifest` and one `terms_snapshot`,
   but GHGRP (BD-005) spans per-year, per-subpart files plus the EIP FOIA RY2024 package, and the FOIA set has no `SRC:` id
   or URL in Appendix I ([U]). Handled: per-year sub-manifests under one WK0-02 manifest digest. The FOIA set is
   captured under a lead-assigned id (open question).
9. **WK0-05 and WK0-09 cover several sources.** §49.7 has one row per WK0 # (`snapshot_id: … "WK0-01".."WK0-10"`), but
   WK0-05 covers `GEO-02` and `EIA-25`, and WK0-09 covers `CA-03`, `CA-26`, `ASY-12` and `ASY-15`. Handled: one snapshot row
   per WK0 # with per-source sub-manifests and statuses. The WK0-nn manifest is the BLAKE3 over the canonical sorted union.
   The row shape is an open question.
10. **The BD-008 split changes the §72.6 ready set.** §72.6 lists BD-008 as a WK0 root. After the split, BD-008.1 and
    BD-008.2 are the ready roots and BD-008 is blocked on them. `check_br` reports this as a warning (ready but not plan
    roots), not as an error.
11. **Two ids for one archive-store ruling.** §69.2 lists "OPEN-DATA-03 / OPEN-DEL-02 | archive owner | 2026-12-15 ·
    BD-002 / BD-289", and §70.16 calls OPEN-DEL-02 "Part VII's OPEN-DATA-03, owner-routed". Handled: BD-001's
    `registries/owner_rulings.toml` carries one row for the pair, listing both ids. The alias row form is an open question.
12. **When pilot outreach starts.** §5.4 says "`p_pilot = 0`; resource M2′; outreach from WK0", while §68.1 F7, §69.2
    OPEN-OWN-03 and §L.2 say "outreach from M0". Handled: BD-016 is a WK0 bead and follows §5.4 and the thesis, so outreach
    starts in week 0. It quotes §69.2's default text unchanged.
13. **BD-019 names four systems, Appendix K.5 lists five.** BD-019's cell: "P04 §5's closest systems (AspenTech AVA,
    Honeywell Forge Plant Cognition, BCG's optimizer, physics-free agent benchmarks)". Appendix K.5 lists five watch items.
    Handled: `docs/delivery/watch_list.md` carries the four named systems plus K.5's academic-merger item, each with its
    claim and the date checked. Nothing is dropped.
14. **"Time triad" is never defined in BD-020's cell.** The BD-020 cell says "the time triad (ADR-024)", but the term
    appears only as a §25.1 heading ("`SimTimeNs` and the time triad"). Handled: BD-020's draft reads it as ADR-024's clock
    type (`SimTimeNs`, amending ADR-003) per §9.1 and §57.4, and asks the lead to confirm.
15. **OPEN-OWN-15 is due "before BD-020", yet BD-020 runs under its default.** §69.2: "OPEN-OWN-15 | owner | before BD-020
    | Ratify the four premises after reviewing attribution | Registries carry lead-default attribution". Handled: BD-020
    proceeds under `attribution = lead_default` while `registries/owner_rulings.toml` shows OPEN-OWN-15 as `Default`. A
    later `Ruled{adr}` status replaces it. No edge was added.
16. **ADR numbering.** §69.1 says new rulings are recorded "continuing the spine's sequence after ADR-028", but ADR-029
    exists and §0.3 says "the next is ADR-030". Handled: BD-001 and BD-020 have the lead assign numbers from ADR-030, and
    PLAN-FORL's ADR register lists ADR-018..029.
17. **Arm 00b is claimed by both BD-013 and BD-038.** The BD-013 cell says "Records both §49.7 arms: 00a, … 00b", while
    §70.17 assigns "G-DATA-SNAP-00:00a | BD-013" and "G-DATA-SNAP-00:00b | BD-038", and §66.3's 00b needs "re-hashed on a
    second machine" (BD-038). Handled: BD-013 writes the 00a record and the 00b copy evidence (linking BD-289's
    receipt), BD-038 records the 00b verdict, and BD-280 joins the two.
18. **Does `SourceGone` pass arm 00a?** §66.3 counts "`SourceGone` plus mirror" as passing 00a, while BD-280's cell says "A
    missing corpus keeps G-DATA-SNAP-00 red". §70.3 reports "two counts: archived outside git, and `SOURCE_GONE` with
    the mirror tried", and BD-013's cell adds "a durable metadata record of an unavailable corpus does not archive its
    bytes". Handled on the stricter reading (BD-013, BD-280 and WP-WK0-03 now agree):
    - `SourceGone{mirror: Some}` with the mirror's bytes held passes 00a for that corpus (§49.7). It is reported in the
      `SOURCE_GONE` count and never in the archived count.
    - `SourceGone{mirror: None}` is accounted for but lost, so it keeps the gate red with a scoped Fail.
    - A planted `SOURCE_GONE` counted as archived is refused.
    - The two denominators never merge.
    Fork D's first draft of BD-013 counted mirror copies as archived. G01 aligned it with WP-WK0-03 and re-applied it.
19. **BD-014's timestamp receipts.** The BD-014 cell says "Each registration carries an RFC 3161 token and a public commit
    hash; one missing either is not counted", which is the `SingleTsaPlusGit` shape that OPEN-DEL-01 says never counts.
    Handled (strictest reading): a counted registration needs two independent TSA receipts plus the commit hash. A
    one-token record is labelled `SingleTsaPlusGit` and is not counted.
20. **Forecast baselines.** §52.4's `ForecastQuestion` says "persistence and seasonal-naive at least", but §10.3 gives F3
    and F4 persistence only and F5 climatology. Handled: BD-015 uses §10.3's per-family baselines.
21. **Whether F4 counts as a public family.** F4 (`EIA-08`) is a §52.4 public family but is not among §49.8's named
    forecast inputs (BD-015 cell: "§49.8 named inputs (WPSR `SRC:EIA-03`, CER `SRC:CA-13`, TCEQ `SRC:ST-25`, FIRMS
    `SRC:GEO-09`, EMTS `SRC:EPA-23` …"). Handled: F4 is not counted toward the "≥ 3 public families" but may still be
    registered.
22. **The phase of KILL-VV-COST.** §67.2: "KILL-VV-COST | M1+ | Nightly > 32 core-hours (BET-VV-04)", while the §70.17
    kill registry places it at WK0 with producer BD-026. Handled: BD-280 records whatever BD-026 decides (Fired, NotFired
    or Pending), and only a Fired verdict triggers the fallback.
23. **No gate-run registry in WK0.** `registries/gate_runs.toml` only arrives with BD-086 at M0. Handled: WK0 `GateRunRef`s
    are cited from each producer's `evidence/<bead>/` in the §66.1 shape and imported unchanged later (as BD-024 does for
    G-WS-01). WP-WK0-03's scenario was aligned to this.
24. **WK0 requirements no bead cell carries.** KILL-RET-LEDGER requires baselines pre-registered "before forecast
    registration" (§10.10), and §10.3 ships the C125/C126 long-horizon entries at WK0. Neither is in any WK0 cell.
    Handled: both are assigned to BD-015, the latter as Internal F9 entries.
25. **Minor items:**
    - BD-015's "S-NPP end by 2026-12-01" against §48.15's S-NPP cessation on 2026-11-02 (both satisfy "by").
    - BD-104's text says BD-280 carries "BD-036's import", but BD-036 is not in the WK0 §70.17 inventory. §70.15 does make
      BD-036 the `ReceiptPredicate` evaluator ("BD-036 evaluates `ReceiptPredicate`s over scoped `GateRunRef`s").
26. **The M1 kill list.** §70.1's M1 kill column omits KILL-SP-TRACT, while §70.17 carries it ("KILL-SP-TRACT | M1 |
    BD-213 | Fired, NotFired or Pending") and BD-213 is titled "M1 exit review (decides KILL-SP-TRACT)". Handled:
    PLAN-FORL and PHASE-M1 list it.
27. **One exit bead for two phases.** BD-242 is the exit for both PHASE-M2 (shared) and PHASE-M2-PUBLIC (§70.2 rule 1).
    Handled: both phase epics cite BD-242, and PHASE-M2's description states the boundary.
28. **FE-41's `GateRunRef` field list** omits the arm and the inputs that §66.1 carries. Handled: PLAN-FORL reproduces
    §66.1's full shape.
29. **Label counts above §72.5's.** The br label counts exceed §72.5's because the BD-008 children inherit their labels.
    Not an error.
30. **Shared M2 has no §70 section.** Its content is split between §70.7 and the §70.1 M2-PUBLIC row. Handled:
    PHASE-M2 takes its scope from the §72.5 "M2 (shared)" row and its exit from BD-242.
31. **§70.1 and §70.7 mix the M2 branches.** The §70.1 M2-PUBLIC row lists the shared gates as its exit gates, and the
    §70.7 "Ships" row mixes shared and M2′ items. Handled: the items are divided by §72.5's bead split, and each M2 phase
    epic states the boundary.
32. **G-EMS-03.** §70.7 says it is "observed at BD-242", but BD-242's acceptance names only the four G-M2PUB gates.
    Handled: the generated §70.17 inventory, which governs, lists BD-332 (which carries G-EMS-03) as observed.
33. **KILL-M5-SCALE.** BD-274's title says it carries the decision, while §70.17 makes BD-335 the decider. Handled:
    BD-335 computes the decision and BD-274 records it.
34. **The M6 epic split.** BD-274's acceptance does not mention splitting the M6 epics, but §72.5 and §72.2 rule 7
    require it. Handled: PHASE-M6 states the split as a plan requirement.
35. **Beads that don't reach BD-259.** WP-M3-03 names only BD-255, BD-256 and BD-258 as non-blocking, yet BD-254 and
    BD-247 do not reach BD-259 either, and BD-256 carries BET-17, one of the WP's gates. Handled: PHASE-M3 states the
    graph fact (§70.17: the graph governs).
36. **"Clarabel permanent".** §70.8 quotes this from B5 and meta, but FE-17 overrides it. Handled: PHASE-M3 follows FE-17.
37. **The owner crate of G-DATA-SNAP-00.** §66.3 names `forl-src` as owner, but `forl-src` is created in WP-WK0-02 and the
    capture beads have no edge to BD-021. Handled (WP-WK0-01): the captures write the §49.7 row shape at capture, and the
    `ArchiveSnapshot` type is re-verified later by BD-035 and BD-038, not at capture (see also item 4).
38. **Minor notes, not conflicts:**
    - The M2-PILOT exit inventory has no "earlier exit record closed" row.
    - §70.11 has no seats or refiner-grounding row.
    - §70.2 rule 10's deadline count is now 33 days, not 34 (today is 2026-11-28).
    - The WP-WK0-03 → WP-WK0-02 edge in §71.3 is a transitive reduction: BD-280 also depends directly on six WP-WK0-01
      beads.

## Open questions for the lead

1. WK0-05 and WK0-09 row shape: one `ArchiveSnapshot` row with several `SRC:` ids and per-source sub-manifests, or one
   row per source under the same WK0-nn?
2. `published` (BD-010): add a field to `QuadTemporalStamp`, or map it onto `valid` or `collected`?
3. Are the pre-2017 DOE CESER SitReps reachable? If not, BD-010 records `SOURCE_GONE` for that range with the mirror
   tried.
4. ICR extraction (BD-004): add a blocking edge to BD-021, or a child bead for the `xtask archive` reproduction?
5. The id form for the EIP FOIA RY2024 GHGRP package, which has no Appendix I `SRC:` id or URL.
6. Should BD-003 do a second EP 724 sweep after 2026-12-20 and before 2026-12-31, to catch final weekly files?
7. TRI scope (BD-006): Basic files only, or Basic Plus as well?
8. The alias-row form for OPEN-DATA-03 / OPEN-DEL-02 in `registries/owner_rulings.toml`.
9. Which role ratifies OPEN-R1-04?
10. Confirm that "time triad" means ADR-024's `SimTimeNs` clock type (§25.1).
11. Which rows BD-329 and BD-335 read from WK0 outputs.
12. The [U] values in the human budget (BD-018).
13. Which refusal code applies when a scratch path is offered as a counted store? BD-002 and BD-289 use exit 2, but no
    code is registered.
14. The WK0 forecast author: the archetype ensemble does not exist yet, so BD-014 and BD-015 use a versioned forecaster
    role.
15. The crate and hash algorithm for the WK0 RFC 3161 client. BD-014 writes SHA-256 for the timestamp imprint and BLAKE3
    for the registration id, marked as guidance.
16. F8 (TCEQ `ST-25`) needs an Analyze grant from BD-375, but BD-015 has no edge to BD-375. F8 is skipped unless that
    grant exists. Should an edge be added?
17. If the WK0 exit falls before 2026-12-31, should BD-280 wait for EP 724, or record the scoped disposition?
18. The WP and phase scenario scripts are assigned to existing beads (BD-013, BD-280 and the exit beads). Is that
    acceptable, or should each get a `.t1` bead?
19. Acceptance fields of the epics are set with extract_ac.py from the description. Confirm that the stage-3 sync keeps
    them aligned.
20. The phase-epic br titles still use stage-1 wording rather than the §70 names (for example "M2: market kernel,
    decision service…"). The brief covers descriptions only, so they were left. Should they be retitled?
21. Seven exit beads do not yet name their scripts: BD-213, BD-242, BD-235, BD-259, BD-268, BD-274 and BD-288. The phase
    epics propose names under a `Guidance (not a plan requirement):` line. Those need reconciling with the exit beads'
    stage-2 descriptions from the owning groups.
22. The phase scenarios refer to "the script named in the WP epic" for WP epics that other groups had not yet written.
    Fill these in on a later pass.
23. Stage-2 splits make the live chain longer than the plan chain. In WK0 it is 12 live beads against 10 in the plan,
    because of BD-034.1 and BD-034.2 (G02). Should §72.5's chain figures be re-derived?
