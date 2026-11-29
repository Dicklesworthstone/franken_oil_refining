# P2 polish log: T2_data_public_1 (public data from WK0 to M2-PUBLIC)

Round P2, slice T2_data_public_1: 47 beads reviewed, 41 changed, 6 unchanged.

Every description write went through `br update <id> --if-unchanged <updated_at> --description-file
desc_P2/<ref>.md`. Where an `## Acceptance Criteria` section exists, the write also passed `--acceptance-criteria
"$(python3 planning/beads_conversion/extract_ac.py <file>)"`. The two WP epics use `## Success Criteria`, so only their
descriptions were written. No conflicts occurred.

New descriptions are in `planning/beads_conversion/desc_P2/<ref>.md`. The private helpers, all named `t2dp1_*`, are in
the session scratchpad: `t2dp1_dump.py`, `t2dp1_patch.py`, `t2dp1_spec{A..H}.py`, `t2dp1_edges.py`,
`t2dp1_requests.py` and `t2dp1_wpac.py`.

Final checks:
- `check_br.py --ids <47 refs>`: `errors: 0`, `descriptions: checked 45, failing 0`.
- `br dep cycles --json`: `count: 0`.
- The remaining warnings are listed in the closing section; none is new.

## Theme findings (what was made consistent)

### 1. One `ArchiveSnapshot` row per WK0 #, with `parts` (§49.7 after P1 S1 G01-8/G01-9)

The current plan sketch gained:
- `parts: Vec<ArchivePart>` (`{part, manifest, terms_snapshot, status}`);
- a per-file `part`;
- a union `manifest`;
- the rule "the row's `status` is `Captured` only when every part is. A second row for a WK0 # is refused."

Before this round, several WK0 beads still said "row(s)" and had no parts. Some also had a second HIFLD/Atlas row or
per-source rows.

Now:
- Every WK0 archive bead (BD-003..BD-012), the WP, BD-002 (schema owner), BD-013 (gate) and BD-289 (durability) use the
  one-row form.
- Each multi-part row names its parts:
  - WK0-01: EPA-21, EPA-22.
  - WK0-02: the 56 (RY, subpart) parts under EPA-11/12/13, plus EPA-14 and the quarantine part
    `local:EIP-FOIA-RY2024`.
  - WK0-05: GEO-02, EIA-25.
  - WK0-09: CA-03, CA-26, ASY-12, ASY-15.
- BD-008.1 and BD-008.2 now say that their status is their part's status.
- The M0 readers BD-065.3 and BD-068 now read their WK0 bytes per part.

### 2. G-DATA-SNAP-00 verdict (P1 S1 G01-18, strict reading)

BD-013 now applies the verdict as follows:
- Held mirror bytes (`SourceGone{mirror: Some}`) pass 00a. They count only in the `SOURCE_GONE` count, so a Pass can
  show fewer than 10 archived.
- No mirror means a lost corpus and a scoped Fail.
- The 00b link row is appended and never rewritten.
- A multi-part row counts as archived only when every part is Captured.

### 3. Store refusals (G01-Q13)

BD-289 uses the 506 subcases `scratch_store_designated` and `store_designation_insufficient` (exit 5).

### 4. Catalogue owner (§60.7)

"sources (schema BD-035, WK0; rows BD-375, BD-048)". Several WK0 beads had a wrong owner; each is corrected.

### 5. Quarantine-only rule (FE-37, §49.3 rule 2)

- `tu` rows and terms that grant nothing affirmative get only `QuarantineCapture` {Fetch, Retain}.
- Their bytes go to the quarantine store, and only the rights-review role reads them.
- An `Analyze` refuses 508 `use_grant_missing`.

This is stated consistently in:
- BD-005 and BD-065.2 (the FOIA part, G04-Q6);
- BD-070.1 (FED-06);
- WP-M0-05 (FED-06, ST-25, ASY-12 and the FOIA part);
- BD-068 (ASY-12, unchanged text, already consistent).

BD-312.4 and BD-070.1 now name the 508 subcases `use_grant_missing` and `use_action_not_granted`, and 508
`UncataloguedSource`.

### 6. Staleness and cadence (G04-I9/Q7/Q8)

The rule:
- Grace is [U] and is declared at registration.
- A row without grace refuses 902 `registry_load_rejected`, and BD-074 fails 603.
- NOAA-21 is not fetched until its product id is pinned (506; G04-I7).

It is now stated in BD-312, BD-316, BD-312.4, BD-070.1 and WP-M0-05. BD-348 and BD-312.3 already had it.

The theme's "τ_ret staleness wording" does not match the beads. τ_ret is §14.7's OriginVec retention threshold, and no
bead in the slice uses it for staleness. WP-M0-05 now says so explicitly.

### 7. G-M0-FIDELITY stratum 3b for every M0-core family (P1 S2 G04-I17), and lineage from WK0 to M0

BD-345 had sealed only the static families and the open assays. BD-063, BD-064, BD-066 and BD-067 did not depend on
the seal.

Now:
- BD-345 seals a withheld prior vintage, or a registered equivalent partition, for each family that publishes during
  M0:
  - EIA-820: prior edition.
  - EIA-814: prior month.
  - FRS: registry-id partition, because FRS has no release history.
  - EDGAR: prior filing window.
  - CER/ECCC/NPRI: prior release.
- BD-345 also seals the live ASY-13 bytes.
- New edges:
  - BD-345 depends on BD-062 (framework and crate) and on BD-014 (the two-receipt RFC 3161 procedure).
  - BD-063, BD-064, BD-066 and BD-067 depend on BD-345.

### 8. RFC 3161 (G03-Q4)

BD-014 now states:
- an unverifiable CMS signature fails closed;
- the pinned `openssl ts` is the verifier of record and the differential oracle;
- the M0 client and verifier live in forl-ingest `forecast_ledger` (BD-049);
- the imprint algorithm is declared before the first registration.

### 9. Owner rows

- OPEN-OWN-03 now reads "outreach from WK0" (BD-001, BD-016, WP-WK0-01).
- BD-001 hands OPEN-OWN-02/-04 to BD-329 by id and digest, and OPEN-OWN-03 to BD-335 (S5 D2/D3).

## Edges added (all with `br dep add`; cycles 0)

| From (blocked) | To (blocker) | Reason |
|---|---|---|
| BD-345 forl-seal3b-yfp | BD-062 forl-ingest-t1g | Prior vintages and ASY-13 are fetched through the framework; the crate hosts `cargo test -p forl-ingest --test bd_345` |
| BD-345 forl-seal3b-yfp | BD-014 forl-fcst0-27e | Seals use the pinned two-receipt RFC 3161 procedure and the `openssl ts` verifier |
| BD-063 forl-i-eia820-8k4 | BD-345 forl-seal3b-yfp | G04-I17: EIA-820 needs a 3b seal before authoring |
| BD-064 forl-i-eia814-umh | BD-345 forl-seal3b-yfp | G04-I17: EIA-814 prior month sealed before authoring |
| BD-066 forl-i-sec-4g5 | BD-345 forl-seal3b-yfp | G04-I17: EDGAR prior window sealed before authoring |
| BD-067 forl-i-ca-6je | BD-345 forl-seal3b-yfp | G04-I17: CER/ECCC/NPRI prior release sealed before authoring |

## Changed beads

| Ref | br id | Summary | Class |
|---|---|---|---|
| BD-345 | forl-seal3b-yfp | Every M0-core family gets a 3b seal. Adds a per-family table of prior vintages or equivalent partitions, the live ASY-13 seal, a GHGRP seal that excludes the FOIA part, and per-part seals. New deps BD-062 and BD-014, with BD-063/064/066/067/065.x listed as outputs. Adds a stale "WK0-10" fix, an acceptance item, 11 tests, e2e steps, log fields, failure modes, and the resolved plan tension plus the census question | structural |
| BD-063 | forl-i-eia820-8k4 | New dep on BD-345 (authoring view). Gates now read 3b on a sealed prior edition, plus 3a if an edition falls in M0. Adds an authoring-view acceptance item and test, the authoring-view digest in logs, and BD-134 as an output (request row 17) | structural |
| BD-064 | forl-i-eia814-umh | New dep on BD-345. Reconciles to the company file's own total, with the aggregate gap reported as a `CoverageResidual` (design, acceptance, quote, test). The tension is marked resolved, the erratum applied, and gates are 3a plus 3b. Adds an authoring-view acceptance item and test | structural |
| BD-066 | forl-i-sec-4g5 | New dep on BD-345 (prior filing window). Gates are 3a plus 3b. Adds an authoring-view acceptance item and test | structural |
| BD-067 | forl-i-ca-6je | New dep on BD-345 (prior release). CA-03 is read from its part of WK0-09. Gates are 3a plus 3b. Adds an authoring-view acceptance item and test, and BD-134 as an output (request row 17). Notes that the F3 feed now follows the seal | structural |
| WP-WK0-01 | forl-wp-wk0-01-r6m | New `ArchiveSnapshot` struct, the one-row paragraph with its 902 reading, and the list of multi-part rows. The date line is now absolute, with the day count derived when read. OPEN-OWN-03 reads "outreach from WK0". The ASY-12 note is resolved | substantive |
| BD-001 | forl-own-qh0 | "Outreach from WK0". BD-329 and BD-335 outputs per S5 D2/D3. New acceptance item: row id and digest are readable, and a digest mismatch is rejected | substantive |
| BD-002 | forl-arcstore-bua | Struct with parts. Schema rules this bead owns: 902 on a duplicate row, an unlisted part or a status mismatch. Acceptance items and tests for duplicate, part mismatch and manifest union; new e2e load step; refreshed quote | substantive |
| BD-003 | forl-a-ep724-9kk | Absolute timing; catalogue owner fixed; one part (FED-25) in the row acceptance; calendar acceptance refreshed; numbering note resolved; quote refreshed | substantive |
| BD-004 | forl-a-icr-xm5 | Catalogue owner fixed. Parts EPA-21/EPA-22, with the CSVs filed under their source part. BD-065.3 listed as a dependent. Parts acceptance item and test | substantive |
| BD-005 | forl-a-ghgrp-hgn | Manifest structure uses parts: the 56 parts, EPA-14, the FOIA quarantine part with 508 (G04-Q6), and `SRC:EPA-36` as the next free id. Row and FOIA acceptance, tests, e2e and DoD; quote refreshed | substantive |
| BD-006 | forl-a-tri-q91 | Basic Plus is counted scope in Scope, Design, acceptance (per-part counts), tests, fixtures, e2e and logging. Catalogue owner fixed; quote refreshed | substantive |
| BD-008 | forl-a-hifld-b34 | One row for WK0-05 with parts GEO-02 and EIA-25, and per-part status rules. Family coverage becomes a diagnostic. Terms per part. The one-row rule replaces the two-row Guidance. Acceptance, tests, e2e, logging, failure modes, and the mixed-status reading and question | substantive |
| BD-008.1 | forl-a-hifld-1-heqf | The hand-off to BD-008 is the `GEO-02` part. Each file carries `part`, and this child's status is that part's status | substantive |
| BD-008.2 | forl-a-hifld-2-rhhm | The hand-off is the `EIA-25` part, with a status rule for the three families | substantive |
| BD-010 | forl-a-doe-uyg | One part (FED-31). Acceptance now reads "in its capture record, mapped to AvailabilityInterval". Erratum noted; quote refreshed | substantive |
| BD-011 | forl-a-cec-xwb | One part (ST-01). Acceptance now reads "Order 3 (`WK0-08`)". Inconsistency resolved; quote refreshed | substantive |
| BD-012 | forl-a-ca-qv8 | "row(s)" removed. Per-source parts design for CA-03/CA-26/ASY-12/ASY-15, a one-row test and summary logging. The ASY-12 WK0-10 note is resolved | substantive |
| BD-013 | forl-snap00-5yf | Parts in the per-corpus test. A multi-part row is archived only when every part is Captured. Pass/Fail per G01-18 (a Pass may show archived < 10). Defines the 00b append-only link row. Acceptance refreshed, plus a one-row item. Per-part threshold; multi-part and duplicate tests; quote refreshed | substantive |
| BD-014 | forl-fcst0-27e | Adds the CMS fail-closed rule; `openssl ts` as verifier of record and oracle; forl-ingest/BD-049 (G03-Q4); two receipts; the imprint algorithm declared first. Adds unverifiable-CMS, differential and imprint tests, logging fields and resolved/ruled notes, and BD-345 as an output | substantive |
| BD-015 | forl-fcst-reg-fiu | F8 Pending until BD-375 records the ST-25 `Analyze` basis: acceptance item and test; quote refreshed | substantive |
| BD-018 | forl-hbudget-wiz | The schema check also rejects undeclared ([U]) values before any gate sizes against them (acceptance, scope, quote) | substantive |
| BD-019 | forl-watch-nkw | Adds App. K.5's academic merger item (five watch items) to the acceptance; quote refreshed | substantive |
| BD-020 | forl-lockadr-jwd | The acceptance names the §25.1 `TimeTriad` and the `SimTimeNs`/`SimDurationNs`/`UtcInstant` types; erratum applied; quote refreshed | substantive |
| BD-289 | forl-arcdur-vm6 | One row per WK0 # with parts; re-hash per part manifest; 506 store subcases (G01-Q13); `parts` immutable. Multi-part test, e2e "exactly once" plus 902, `part` in logs | substantive |
| WP-M0-05 | forl-wp-m0-05-hcz | Adds BD-312.4 and BD-070.1 to the fit, families, children list and e2e. New seal deps and the 3b-for-every-family rule. Quarantine-store and rights-review wording; cadence and grace rule; a WK0-to-M0 lineage paragraph; τ_ret disambiguation | substantive |
| BD-065.1 | forl-i-epa-1-r11w | FRS is scored in 3a and 3b. The 3b holdout is a registry-id partition, since FRS has no history. Authoring-view acceptance item and test; gates line | substantive |
| BD-065.2 | forl-i-epa-2-9lie | The UseGrant is scoped to EPA-11..14. The FOIA package is the quarantine-only part of WK0-02, read only by the rights-review role. New acceptance item (508 `use_grant_missing`) and two tests | substantive |
| BD-065.3 | forl-i-epa-3-gwv5 | Reads the WK0-01 parts (EPA-21/EPA-22) and WK0-04 (EPA-17) per part through BD-013 locators. Acceptance item (506 on an unadmitted file, and on a file a `Partial` part lists as missing) and two tests | substantive |
| BD-070.1 | forl-wp-m0-05-hcz.2 | FED-06 gets a QuarantineCapture grant, the quarantine store and rights-review-only reads; Analyze refuses 508 `use_grant_missing`. Catalogue-first (508 `UncataloguedSource`). Grace rule (902/603). Three tests and extended log fields | substantive |
| BD-312 | forl-forecastfeeds-klb | Grace is [U] and declared at registration (902, and 603 downstream) in design and acceptance. NOAA-21 is not fetched until pinned (G04-I7). EPA-24/CA-25/CA-41 resolved through BD-312.4. Two tests; BD-134 output (request row 17) | substantive |
| BD-312.4 | forl-wp-m0-05-hcz.1 | Catalogue-first, with the 508 `UncataloguedSource` / `use_grant_missing` / `use_action_not_granted` subcases. Grace refusal 902 and BD-074 603; `Delayed`/`Stale`. Four tests, e2e assertions, and log fields (release, availability basis, grant, cadence row) | substantive |
| BD-316 | forl-cadence-xhe | The BD-086 input names gates.toml, gate_runs.toml and the VvClaimRow schema, held in `br` only (§72). BD-074 added as a consumer (603). New acceptance item: a row without grace refuses 902 | substantive |
| BD-007 | forl-a-nei-7d3 | `parts` (one part, EPA-17) | marginal |
| BD-009 | forl-a-csb-dkv | `parts` (one part, FED-14) | marginal |
| BD-016 | forl-pilot-uvj | "Outreach from WK0" (two places); errata-applied note | marginal |
| BD-062 | forl-ingest-t1g | BD-345 listed as a consumer (prior-vintage fetch, ASY-13, crate) | marginal |
| BD-065 | forl-i-epa-dr9 | Gates sentence: FRS in strata 3a and 3b (G04-I17) | marginal |
| BD-068 | forl-i-assay-iqi | Lineage input: the ASY-12, CA-26 (= ASY-14) and ASY-15 parts of WK0-09 through BD-345. ASY-13 is live | marginal |
| BD-069 | forl-i-ext-qun | "FED-14 is WK0 corpus 2 (deadline order 6)" changed to corpus 6 (`WK0-06`, deadline order 2) | marginal |
| BD-292 | forl-retm0-jgx | The BD-086 input names gates.toml, gate_runs.toml and VvClaimRow, held in `br` only (§72) | marginal |

Counts: changed 41, of which 5 structural, 28 substantive and 8 marginal.

## Reviewed and unchanged

| Ref | br id | Reason |
|---|---|---|
| BD-017 | forl-revrec-wtc | The external-reviewer bead for KILL-M0-1. Its acceptance matches the plan, and it has no public-data surface |
| BD-342 | forl-counselterms-9ri | Consistent with FE-37 and the quarantine-only rule; no stale lineage |
| BD-312.1 | forl-forecastfeeds-1-0jtw | Cadence registration is out of scope (BD-312). Its 902/506/510 refusals and vintages are consistent |
| BD-312.2 | forl-forecastfeeds-2-9xrz | Already names the 508 subcases and the ST-25 quarantine-only rule; cadence registration is in BD-312 |
| BD-312.3 | forl-forecastfeeds-3-gk5w | Already carries G04-I7/Q7 (NOAA-21 unpinned refuses 506) and the 902 dictionary rule |
| BD-348 | forl-nrc-09p | Already carries G04-I9/Q7 (grace declared at registration, fail-closed) |

## Requests (`logs/P2_requests.md`)

Applied and marked `APPLIED T2_data_public_1`:
- Lead row "BD-294, BD-281, … BD-292, BD-316": BD-292 and BD-316 now name the BD-086 registries, and the edge is held
  in `br` only. The other targets belong to other slices.
- Lead row "any bead whose verbatim plan acceptance changed in P1": quotes and acceptance refreshed in BD-002, BD-003,
  BD-005, BD-006, BD-010, BD-011, BD-013, BD-014, BD-015, BD-018, BD-019, BD-020 and BD-064.
- T6_market_plan_commercial_1 row "BD-063, BD-312, BD-067": BD-134 (IMP-1) added under Outputs in all three.

Appended for other slices:
- BD-035 forl-src-g8d (T1_substrate_vv_exits_1): `ArchivePart`/`parts`, the per-file `part`, and the decode checks
  (duplicate WK0 #, unlisted part, status disagreement), each 902 `registry_load_rejected`.
- BD-038 forl-arcverify-jg8 (T1_substrate_vv_exits_1): per-part and union re-hash; append the 00b link row in BD-013's
  format; 902 on a duplicate row.
- BD-280 forl-wk0exit-iek (T1_substrate_vv_exits_3): join 00a per part; a mirror-held SourceGone passes but counts only
  in SOURCE_GONE; no mirror is a scoped Fail; the denominators stay separate.

No request to BD-076 or BD-078 was needed. BD-076 already scores 3b on "a withheld prior vintage for families that
publish during M0", including EIA-814.

## Plan errors found (quoted; not fixed)

1. §49.7, `planning/plan_parts/10_partVII_appI.md` line 962: "the row's `status` is `Captured` only when every part
   is."
   - The plan gives no row status for mixed parts, for example one part `Captured` and another
     `SourceGone{mirror: Some}`.
   - It also does not say how `SourceGone{last_seen, mirror}` aggregates across parts.
   - The beads (BD-008, BD-013) record such a row as `Partial` and evaluate 00a per part.
2. Same paragraph: "A second row for a WK0 # is refused." No refusal code is named. The beads read it as 902
   `registry_load_rejected` (exit 5), the §60.9 row for a §60.7 registry load-time invariant.
3. §49.8 M0-core table, line 1016: "| Independent census inputs | `EPA-15` (TRI), `ST-03` (CEC list), `CA-46`, `CA-21`,
   `CA-19` (rosters) | the crosswalk census check (§50.4) |".
   - Step 3b (line 1032) says "3b (every M0-core family; P1 S2 G04 I17)".
   - The plan does not say whether these census inputs are scored fidelity families that need a seal. BD-345 invents
     no seal for them.
4. Brief theme, not plan: the theme's "τ_ret staleness wording" conflates §14.7's OriginVec retention threshold τ_ret
   with BD-316's cadence staleness (`grace_window`/`Delayed`/`Stale`). No bead misuses τ_ret.

## Questions for the lead

1. Mixed part status. Should a multi-part row with a Captured part and a mirror-held SourceGone part be `Partial`, with
   00a evaluated per part (current bead reading)? Or should it be `SourceGone` with the mirror?
2. Census inputs. Are `EPA-15`, `ST-03`, `CA-46`, `CA-21` and `CA-19` scored G-M0-FIDELITY families that need a 3b
   seal in BD-345? If so, which partition? (This also affects BD-071, slice T2_data_public_2.)
3. Duplicate WK0 row. Is 902 `registry_load_rejected` the right code for "A second row for a WK0 # is refused", or
   should a dedicated subcase be added to §60.9?
4. BD-345 now depends on BD-062 and BD-014, so the seal waits for the ingest framework and the RFC 3161 procedure. The
   parsers that publish during M0 now wait for the seal. Confirm this ordering on the M0 critical path (P3 can measure
   it).
5. Prior vintages. Which prior vintages do EIA-820 and the overwritten CER files still serve [U]? BD-345 falls back to
   a registered equivalent partition, recorded before authoring.
6. BD-001 row-digest contract. Is the Day-1 checker's rejection of a digest mismatch, for the OPEN-OWN rows that
   BD-329 and BD-335 read, the intended reading of S5 D2/D3?

## Warnings left (not errors)

- `check_br` reports `ready_not_in_roots: ["BD-008.1", "BD-008.2"]`. These stage-2 children of a WK0 root have no
  blocking deps, so they are legitimately ready with their parent. This predates P2.
- `extra blocking edge` warnings are the edges added in P1 and P2, held in `br` only (§72).
