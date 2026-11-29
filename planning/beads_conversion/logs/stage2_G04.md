# Stage 2 log · G04 (WP-M0-05 Fenceline ingest, WP-M0-06 Crosswalk/site table/fidelity, WP-M0-09 M0 spikes)

Elaborator G04. I wrote every description in `planning/beads_conversion/desc_r1/` and applied it with
`br update --description-file` and `--acceptance-criteria "$(extract_ac.py …)"`. Every br command ran from the project
root with `RUST_LOG=error` and `--lock-timeout 60000`.

What I did not do:
- I edited no plan file, `.beads/` file or other project file, and deleted nothing.
- I used no git.

Fork attempts hit the concurrent-subagent limit, so all of the work was done on the main thread. After a usage-limit
reset, the coordinator asked me to check every draft against `br show` before continuing. I did. The 19 drafts that
existed had all been applied, and the work resumed at BD-352.

## Per-bead lines (non-empty lines written)

| BD | br id | lines | children | structural changes |
|---|---|---|---|---|
| BD-062 | forl-ingest-t1g | 244 | 0 | none |
| BD-316 | forl-cadence-xhe | 139 | 0 | none (gate bead G-DATA-CADENCE-01) |
| BD-312 | forl-forecastfeeds-klb | 140 | 3 | split; stays task as integration step; blocked by BD-312.1..3 |
| BD-312.1 | forl-forecastfeeds-1-0jtw | 86 | — | new child (EIA-03/-04/-09 via EIA-01); parent-child forl-wp-m0-05-hcz; blocked by BD-062, BD-048, BD-316, BD-375 |
| BD-312.2 | forl-forecastfeeds-2-9xrz | 81 | — | new child (EIA-15, EIA-17, ST-25 internal); same edges |
| BD-312.3 | forl-forecastfeeds-3-gk5w | 81 | — | new child (CA-13, CA-12, GEO-09, EPA-23); same edges |
| BD-292 | forl-retm0-jgx | 139 | 0 | none (gate bead G-RET-01/02/03) |
| BD-063 | forl-i-eia820-8k4 | 94 | 0 | none |
| BD-064 | forl-i-eia814-umh | 106 | 0 | none |
| BD-345 | forl-seal3b-yfp | 121 | 0 | none |
| BD-065 | forl-i-epa-dr9 | 107 | 3 | split; stays task as integration step; blocked by BD-065.1..3 |
| BD-065.1 | forl-i-epa-1-r11w | 67 | — | new child (FRS EPA-01/-03); parent-child WP epic; blocked by BD-062, BD-013, BD-345 |
| BD-065.2 | forl-i-epa-2-9lie | 74 | — | new child (GHGRP EPA-11..-14); same edges |
| BD-065.3 | forl-i-epa-3-gwv5 | 75 | — | new child (NEI EPA-17, ICR EPA-21/-22); same edges **plus a new blocking edge to BD-004 (forl-a-icr-xm5)**. Reason: BD-065's acceptance requires BD-004 to qualify the ICR extraction, but the plan gives no edge. BD-004 is already a transitive ancestor through BD-013, so the edge adds no new ordering. |
| BD-066 | forl-i-sec-4g5 | 89 | 0 | none |
| BD-067 | forl-i-ca-6je | 108 | 0 | none (not split: same-shape Canadian feeds in one crate, one session) |
| BD-068 | forl-i-assay-iqi | 109 | 0 | none |
| BD-348 | forl-nrc-09p | 102 | 0 | none |
| BD-069 | forl-i-ext-qun | 94 | 0 | none (not split: six same-pattern Tier-A feeds, one session) |
| BD-070 | forl-xwalk-frv | 161 | 0 | none |
| BD-071 | forl-census-0vj | 101 | 0 | none |
| BD-072 | forl-g-xwalk-l4u | 115 | 0 | none (gate bead G-M0-CROSSWALK) |
| BD-073 | forl-pubtab-ffd | 98 | 3 | split; stays task as integration step; blocked by BD-073.1..3 |
| BD-073.1 | forl-pubtab-1-frvg | 65 | — | new child (atlas row, labels, 202); parent-child forl-wp-m0-06-bct; blocked by BD-070, BD-048, BD-073.2 |
| BD-073.2 | forl-pubtab-2-7lr2 | 70 | — | new child (guard wiring, 513); blocked by BD-048, BD-070 |
| BD-073.3 | forl-pubtab-3-pv6j | 65 | — | new child (ObservedEventCluster, NRC/FIRMS monitor); blocked by BD-070, BD-348, BD-312, BD-048, BD-073.2 |
| BD-074 | forl-livedep-cgz | 82 | 0 | none |
| BD-297 | forl-pubrec-g6r | 106 | 2 | split; stays task as integration step; blocked by BD-297.1..2 |
| BD-297.1 | forl-pubrec-1-v1cp | 72 | — | new child (exact-rational GRD-PUB-03 helper); parent-child WP epic; blocked by BD-073, BD-074 |
| BD-297.2 | forl-pubrec-2-tlqt | 62 | — | new child (seeded corpus); blocked by BD-073, BD-074, BD-297.1 |
| BD-352 | forl-pubviews-m44 | 92 | 0 | none |
| BD-075 | forl-reader-9eq | 84 | 0 | none |
| BD-076 | forl-blind-gl0 | 101 | 0 | none |
| BD-077 | forl-extrev-3rv | 82 | 0 | none |
| BD-078 | forl-g-fid-igl | 127 | 0 | none (gate bead G-M0-FIDELITY; exit rule scoped) |
| BD-094 | forl-sp03-qqsa | 89 | 0 | none |
| BD-095 | forl-spfspd-82hl | 69 | 0 | none; status kept `deferred` with `conditional:SP-03-below-30` (held) |
| BD-096 | forl-spclar-trph | 96 | 0 | none |
| BD-097 | forl-spadr-ssea | 83 | 0 | none (exit rule readout) |
| WP-M0-05 | forl-wp-m0-05-hcz | 84 | — | epic description replaced |
| WP-M0-06 | forl-wp-m0-06-bct | 80 | — | epic description replaced |
| WP-M0-09 | forl-wp-m0-09-zpe | 55 | — | epic description replaced |

How the children are ordered:
- **BD-312's three children run in parallel.** No child needs another child's output, so the plan's chained
  ordering (§72.2 rule 7) is not used.
- **BD-073.2 (the guard) comes before BD-073.1 and BD-073.3.** Both publish through it, so this is a real dependency.
- **BD-297.1 comes before BD-297.2.** The corpus contains the helper's cases.

I ran `br dep cycles --json` after every structural change: 0 cycles each time.

No E2E test bead (`.t1`) was added:
- In WP-M0-06 and WP-M0-09, the gate beads (BD-072, BD-078, BD-297, BD-094/096/097) run their gates end to end with e2e scripts.
- WP-M0-05's gate, G-M0-INTEGRITY, is produced by BD-103, which sits outside G04.

## Plan inconsistencies found and how I handled each

1. **FE-37 versus the census inputs.**
   - §49.8 lists as census inputs "`EPA-15` (TRI), `ST-03` (CEC list), `CA-46`, `CA-21`, `CA-19` (rosters)".
   - Appendix I classifies `ST-03` as "C/FR {at,tu}", `CA-46` as "C/FR {cp}" and `CA-21` as "C/IM {nc,tu}".
   - §49.3 rule 2: "A row carrying `TermsUnverified`, or whose captured terms grant nothing affirmative, gets exactly one grant … {`Fetch`, `Retain`} … `Analyze` and `Fit` wait for a recorded grant."
   - BD-375 covers only ST-01, ST-02, ST-11, ST-25 and ASY-12.
   - *Handled:* BD-071 quarantines these three rows (508 if analysed without a grant) and declares a fallback census: Subpart Y + TRI for the US, CER `CA-19` for Canada. BD-070 treats the `CA-46`/`CA-21` seeds the same way. Reported; this needs a lead ruling.
2. **BD-352's "credit tapes".**
   - BD-352's acceptance says "the compliance-credit cost tracker relays BD-312's credit tapes".
   - BD-312 ingests only EMTS RIN generation, `EPA-23`.
   - §52.6 names "RINs `SRC:EPA-24`, CFR `SRC:CA-25` and Québec SPEDE/WCI auctions `SRC:CA-41`", and no G04 bead ingests any of them.
   - §52.6 Delivery reads "[U: assign an executing WP and verify the full source and rights receipts]".
   - *Handled:* tracker rows stay inactive with reason `NoProducer`, following §52.6's activation rule. EPA-23 is shown as volumes, never as costs. Reported.
3. **`forl-public`'s crate dependencies.**
   - §60.3 lists `forl-public` deps as "crosswalk, ingest; archetype, recon (M1); geo-sa (M2)".
   - BD-073 requires the guard "through BD-035's `RightsOps::publishable_public`", which lives in `forl-src`.
   - *Handled:* BD-073 and BD-073.2 state that a direct `forl-src` dependency is needed. Reported; no bead edge is needed, because BD-035 is already an ancestor.
4. **BD-064's reconciliation target.**
   - BD-064's acceptance: "totals reconcile to the published monthly import total".
   - §51.4 and the CSV: the company file excludes estimates that the aggregate tables include.
   - *Handled:* BD-064 reconciles to the company file's own total and reports the gap to the aggregate tables as a coverage residual that is never allocated (FE-37).
5. **Who owns refusal 510.**
   - §60.9 gives the owner of "510 | lookahead_violation" as `forl-observe` (M1).
   - The key row "`vintage_not_observed` | 510 … | forl-observe, forl-ingest" covers the M0 case.
   - *Handled:* at M0, `forl-ingest` raises 510 (BD-062, BD-064 and the other ingest beads). Noted.
6. **BD-065 has no edge to BD-004.**
   - BD-065's acceptance: "BD-004 must qualify the ICR extraction before ingestion".
   - Its plan deps are only BD-062, BD-013 and BD-345.
   - *Handled:* I added the edge on child BD-065.3 only (see table). BD-004 was already a transitive ancestor through BD-013.
7. **FIRMS satellites.**
   - The CSV status for `GEO-09`: "SNPP production ceased 2026-11-02; Terra observations cease 2026-12-01".
   - *Handled:* BD-312.3 and BD-073.3 use VIIRS NOAA-20/21. The NOAA-21 product id is [U]. Reported.
8. **G-RET-03's label.**
   - §12.8: "**G-RET-03 (M0, TARGET)**".
   - §66.9 registers it as an M0 Kind I gate.
   - *Handled:* BD-292 records it as a measured gate with planted and honest fixtures. Noted.
9. **No per-source grace intervals.**
   - The plan gives none.
   - *Handled:* BD-316 and BD-348 take deadline and grace from the registry and mark them [U].
10. **WK0 corpus numbering.**
    - §49.7's table has both "Order" and "WK0 #" columns.
    - §48.13 and §49.8 say "WK0-10" for ASY-12, which is corpus 9, deadline order 10.
    - *Handled:* descriptions cite "corpus N (deadline order M)". Noted.
11. **`CA-13` appears twice.**
    - It is in the M0-core family "CER, ECCC, NPRI" (§49.8; BD-067) and in BD-312's forecast feeds (BD-312.3).
    - *Handled:* one shared `Parser`. Whichever bead lands it first owns it. Reported.
12. **Seeds and links with no ingest bead.**
    - §50.5 seeds Canada from `CA-46`, `CA-21`, `CA-19`, and joins AER/Petrinex and Québec `CA-40`.
    - §50.3 step 7 links `FED-06`, `FED-19`; step 3 uses `EIA-20`.
    - No G04 ingest bead produces AER, `CA-40`, `FED-06`, `FED-19` or `EIA-20`.
    - BD-070 has no plan edge to BD-064 (EIA-814 site ids, step 2) or BD-069 (PHMSA OPIDs, step 7).
    - BD-071 has no edge to BD-067 (`CA-19`).
    - *Handled:* BD-070 links these in a later crosswalk vintage once the sources are ingested. BD-071 parses the CER roster from its own captured bytes. No edges added. Reported.
13. **`ExternalIdLink` has no method field.**
    - BD-070's acceptance: "Every link records method and evidence".
    - §50.2's `ExternalIdLink` sketch has no method field.
    - *Handled:* the method and evidence references are carried inside `MatchConfidence`. Reported.
14. **"100% of Canadian sites" versus typed exceptions.**
    - §66.3 and BD-072's acceptance: "100% of Canadian sites".
    - §50.4 (b) allows "a typed exception … at most 2 exceptions".
    - *Handled:* BD-072 records both the strict match rate and the match-or-exception rate, and passes on §50.4 (b). Reported for a ruling.
15. **CER's refinery count.**
    - The CSV for `CA-19`: "16 operating refineries".
    - G-M0-CROSSWALK's Canadian set is "17 refineries, 6 upgraders and Come By Chance".
    - *Handled:* BD-071 reports the difference and does not reconcile it.
16. **No operating characteristics for two gates.**
    - §66.1: "Every statistical gate row declares p_good, p_bad and P(pass)".
    - The plan gives none for G-M0-CROSSWALK (e) (a held-out sample of ≥ 30) or for G-M0-FIDELITY.
    - *Handled:* flagged in BD-072 and BD-078. None invented.
17. **Which families need a 3b score.**
    - §49.8 defines 3b for "static, frozen or off-cycle families".
    - §66.3: "each M0-core family needs a 3b score".
    - *Handled:* BD-345 also seals a withheld prior vintage for each 3a family, before authoring. BD-076 and BD-078 score both. Reported.
18. **Layer B capture.**
    - §48.13 says FORL "stores URLs, sample dates and hashes, never the files" for Layer B.
    - §49.3 rule 2 grants quarantine capture {Fetch, Retain}.
    - *Handled:* BD-068 reads this as capture into the quarantine store for rights review only. Noted.
19. **Exhausted work budget in GRD-PUB-03.**
    - §52.5 withholds an exhausted-budget audit "with 513", although 903 `work_budget_exhausted` exists.
    - *Handled:* BD-297.1 follows §52.5 and uses 513. Noted.
20. **Priority mismatches.**
    - Bead priority P1 versus CSV priority P0 for `EIA-08`, `FED-42` and several Canadian rows.
    - *Handled:* both are kept as given.

## Open questions for the lead

1. Grant or rule on `Analyze` for the census inputs `ST-03`, `CA-46` and `CA-21` (item 1). Otherwise, confirm the fallback census.
2. Assign producers for `EPA-24`, `CA-25` and `CA-41` (the credit tracker), and for AER, `CA-40`, `FED-06`, `FED-19` and `EIA-20` (the crosswalk).
3. Confirm the Canadian G-M0-CROSSWALK reading: does it allow ≤ 2 typed exceptions (§50.4 b), or require a strict 100%?
4. Should BD-070 have plan edges to BD-064 and BD-069, and should BD-071 have one to BD-067?
5. Operating characteristics for G-M0-CROSSWALK (e) and G-M0-FIDELITY, or a recorded exception under §66.1.
6. Rights of the EIP FOIA RY2024 GHGRP package (Appendix I is silent).
7. The NOAA-21 FIRMS product id, and grace intervals per source.
8. Confirm BD-074's staleness reading, which ties "live" to BD-316's cadence deadline plus grace.
