# P3 polish log: C09_ingest_public

This slice covers 45 beads in forl-ingest, forl-crosswalk, forl-public and forl-geo-sa. Every bead was read in full from
`br show --json`. The rulings files (P1 S2, P2R R1/R2, P1 lead decisions, P2R errata) were checked against each ref
before it was changed. Description writes used `br update --description-file … --if-unchanged <updated_at>`, and
`--acceptance-criteria` was set from `extract_ac.py` whenever the checklist changed. The private helpers are
`c09_dump.py`, `c09_scan.py` and `c09_apply.py` (exact-string edits, each anchor unique, write verified by re-reading)
in the session scratchpad. The new descriptions are in `desc_P3/<ref>.md`.

Checks:
- `br dep cycles --json` was empty after each of the two edge additions.
- `check_br.py --ids <45 refs>` reported errors 0, with 43 descriptions checked and 0 failing.

Write incident (fixed): applying the logging-profile spec a second time duplicated two inserted bullets in 29 beads. A
second spec removed each duplicate, and a re-read confirmed exactly one copy per bead.

## Changed beads

| Ref | br id | Summary | Class |
|---|---|---|---|
| BD-220 | forl-geosa-isr4 | **Edge BD-220 → BD-297 added** (acyclic). `geo-sa` releases cite the G-DATA-GUARD-01 `GateRunRef` and are withheld with 601 otherwise. §48.9 status for `ST-25`/`ST-21..-24`, which are internal-only, with analysis only under a recorded `UseGrant`. VNF `GEO-07` is licensed, so it is internal, and the public index uses only publishable components (DESIGN reading). NOAA-21 is fetched only once its id is pinned (G04-I7). Four tests, e2e steps 4–6, planted-defect rows, `e2e`/`refusal`/`receipt` log profiles, and 508/509/601 keys and fixes. **Priority p2 → p0** (it blocks BD-242, the M2 exit, which is p0) | structural |
| BD-076 | forl-blind-gl0 | **Edge BD-076 → BD-049 added** (acyclic). Protocol and seal receipts go through forl-ingest's RFC 3161 port plus the pinned `openssl ts` reference. A receipt counts only when both return Verified with a verifier id (same rule as BD-050), under `TwoIndependentTsa` (R2-04). Seals are re-verified before unseal. Two tests; verifier ids in the protocol record; `refusal` profile | structural |
| BD-313 | forl-hcwinputs-6ks8 | **P3 request (lead, ×2):** `ST-03` is a run-time grant input (`grants_digest`). HC-27 is delivered `Pending{awaiting}`, never dropped. An analysis read refuses 508 `use_grant_missing`. Per-row §48.9 status for ST-01/-02/-03/-17/-25. ST-25 added to the sources table (HC-10 trail). `Ready`/`Pending` bundle status, counted by BD-193 as unscorable against the seven (R1 Q5 interval rule). Three AC items, five tests, an e2e step and log fields | substantive |
| BD-070 | forl-xwalk-frv | The Canadian seed now follows the post-P2R §50.5: CER `CA-19` + ECCC join + Québec `NUM_SAGO` (`CA-40`), with `CA-46`/`CA-21` quarantined until granted. The e2e refusal is corrected from `use_action_not_granted` to `use_grant_missing` (§49.8). AC item; tests `canadian_seed_from_granted_records` and `num_sago_seed_strict_string` | substantive |
| BD-071 | forl-census-0vj | The stale "until they are applied" note is replaced by the now-applied §50.4 text (quoted). The e2e refusal is corrected to `use_grant_missing`. The Canadian fallback includes the ECCC join. §48.9 ST-03 quote. New `SharedWithSeed` marking for Canadian confirmations whose only census source is a seed source (DESIGN reading; lead question). Two AC items and one test | substantive |
| BD-072 | forl-g-xwalk-l4u | The report names the census inputs used and those excluded by rights. A record carrying a quarantined entry refuses 508 before scoring. The `SharedWithSeed` count is a report line beside arm (b), never a verdict input. Typed exceptions stay non-matches. AC item, two tests, lead question | substantive |
| BD-063 | forl-i-eia820-8k4 | **P3 request (§48.9):** no state-agency row is consumed; the EIA-07 PADD/state tables are federal Tier-A rows; §48.9 quoted; test `no_state_agency_row_consumed`; `e2e`/`refusal` log profiles | substantive |
| BD-064 | forl-i-eia814-umh | **P3 request (§48.9):** as BD-063 (the "UNKNOWN PROCESSOR-<state>" aggregates are federal EIA-08 rows); test; log profiles. **Priority p1 → p0** (it blocks BD-070, BD-076, BD-313, BD-192 and BD-193) | substantive |
| BD-066 | forl-i-sec-4g5 | **P3 request (§48.9):** FED-42 only, no state rows; §48.9 quoted; test; log profiles. **Priority p1 → p0** (blocks BD-070) | substantive |
| BD-067 | forl-i-ca-6je | **P3 request (§48.9):** no state rows; Canadian rows classified (`CA-19` B-at; `CA-46`/`CA-21` quarantine-only, BD-071; `CA-40`, BD-070.1); test. The Scope line "whichever bead lands it first owns it" is replaced with binding G04-I11 (this bead owns `CA-13`). The stale "no ingest bead" open question is marked resolved (G04-I12/Q2); AER is an owner item. Log profiles. **Priority p1 → p0** (blocks BD-070, BD-071, BD-312.3, BD-134), with the priority note updated | substantive |
| BD-073 | forl-pubtab-ffd | **Public releases cite BD-297's guard.** The Guidance becomes a requirement: publish yields a candidate, and `release` needs a current covering G-DATA-GUARD-01 Pass `GateRunRef`, otherwise 601 `gate_run_scope_mismatch` (exit 8; R2-29 precedent). This avoids a cycle, because BD-297 depends on BD-073. Receipt profile; AC item; four tests; e2e step 10; failure mode; lead question on the code | substantive |
| BD-073.2 | forl-pubtab-2-7lr2 | `Published` is a candidate that records the guard build digest; it becomes public only through BD-073's release step. The corpus calls `publish()` only. AC item, test, `e2e` profile | substantive |
| BD-073.3 | forl-pubtab-3-pv6j | Per-row §48.9 status of each monitor state layer (ST-25, ST-21..-24, ST-17..-20, ST-16/-19, ST-01/-03), all internal-only. The monitor is released only through BD-073's release step (601). AC item, two tests, e2e and failure-mode lines, log profiles | substantive |
| BD-073.4 | forl-wp-m0-06-bct.1 | The `forecast_ledger::admit` lint is scoped to `PublicQuestion` registrations (§10.2 makes the ledger the sole admitter for both axes; lead question). The entry never verifies receipts; `admit` does, through the port plus `openssl ts` and `TwoIndependentTsa`. AC wording and test updated | substantive |
| BD-297 | forl-pubrec-g6r | The release-citation Guidance is promoted to a requirement (§66.3 Fail column): the `GateRunRef` scope names the guard build digest, and a non-covering or missing Pass withholds the release with 601. BD-220 added to the later public products. AC item, two tests, e2e step 7, failure mode | substantive |
| BD-352 | forl-pubviews-m44 | Views are released through BD-073's release step (601 on a rebuilt guard). Per-row §48.9 status for CARB, WA/OR and CEC rows. AC item, two tests | substantive |
| BD-345 | forl-seal3b-yfp | Seal receipts: `TwoIndependentTsa` (R2-04), verifier id per receipt, and re-verification through forl-ingest's port plus `openssl ts` before BD-076 unseals; a disagreement makes a 3b gap (G03-Q4). Test text; `e2e`/`refusal` log profiles | substantive |
| BD-189 | forl-pubarch-17bg | Hindcast projections show X, misses and U against the fixed seven with BD-193's interval-rule verdict; dropping an unscorable event fails the lint (R1 Q5). The release is withheld with 601 on a non-covering guard record. Two AC items, two tests | substantive |
| BD-190 | forl-spectag-2vf3 | Release withheld with 601 on a non-covering guard record; test; `refusal` profile. **Priority p2 → p1** (blocks BD-236, p1) | substantive |
| BD-238 | forl-fleet-w4y5 | Export goes through BD-073's release step (601 on a non-covering guard record). **Priority p2 → p1** (blocks BD-239, p1) | substantive |
| BD-062 | forl-ingest-t1g | Notes that forl-ingest hosts the single RFC 3161 port (BD-049) used by BD-049, BD-073.4, BD-345 and BD-076 with the `openssl ts` reference. The OPEN-WDG-08 state rows stay internal-only and quarantine-only after verification (§48.9, §49.8) | marginal |
| BD-065 | forl-i-epa-dr9 | Stale notes replaced by binding rulings: G04-I6 (BD-065.3 → BD-004 edge confirmed) and G04-Q6 (EIP FOIA RY2024 quarantine-only, 508 `use_grant_missing`); log profiles | marginal |
| BD-069 | forl-i-ext-qun | "No direct plan dependents" now states that BD-070 blocks on it in `br` (G04-Q4); log profiles. **Priority p2 → p0** (blocks BD-070) | marginal |
| BD-073.1 | forl-pubtab-1-frvg | `CA-46`/`CA-21` atlas tuples: quarantine-only until the owner's grant (G04-I1/Q1; P2R lead decision), not "internal (OPEN-DATA-02)"; `refusal` profile | marginal |
| BD-068 | forl-i-assay-iqi | `e2e` log profile. **Priority p1 → p0** (blocks BD-076) | marginal |
| BD-075 | forl-reader-9eq | `refusal` log profile. **Priority p1 → p0** (blocks BD-076, BD-078) | marginal |
| BD-065.1, BD-065.2, BD-065.3 | forl-i-epa-1-r11w, forl-i-epa-2-9lie, forl-i-epa-3-gwv5 | §72.3 `e2e` and `refusal` profile fields added to Logging | marginal |
| BD-070.1, BD-312.1, BD-312.2, BD-312.3, BD-312.4, BD-348 | forl-wp-m0-05-hcz.2, forl-forecastfeeds-1-0jtw, -2-9xrz, -3-gk5w, forl-wp-m0-05-hcz.1, forl-nrc-09p | §72.3 `e2e` profile fields added | marginal |
| BD-077, BD-297.1, BD-312, BD-316 | forl-extrev-3rv, forl-pubrec-1-v1cp, forl-forecastfeeds-klb, forl-cadence-xhe | §72.3 `refusal` profile fields added | marginal |
| BD-292 | forl-retm0-jgx | §72.3 `e2e` and `refusal` profile fields added | marginal |

Totals: reviewed 45, changed 40. Structural 2 (BD-220, BD-076). Substantive 18. Marginal 20 (the four grouped rows
above hold 14 beads).

## Unchanged beads

- **WP-M0-05** (forl-wp-m0-05-hcz). The epic summary is accurate: it describes BD-070.1's sources, FED-06 quarantine
  and the grant rules, and the changes made here are child-level.
- **WP-M0-06** (forl-wp-m0-06-bct). It already states the census Analyze default and the G-DATA-GUARD-01 Fail column,
  and it lists the later public products.
- **BD-074** (forl-livedep-cgz). Staleness follows binding G04-Q8, all log profiles are present, and the
  proof-in-receipt line is correctly Guidance.
- **BD-078** (forl-g-fid-igl). The OC, `StudyDecl`, 715 and `GateRunRef` are consistent with BD-076 and BD-345, and all
  log profiles are present.
- **BD-297.2** (forl-pubrec-2-tlqt). The corpus spec matches the §66.3 predicate, and its `e2e` and `refusal` profiles
  are present. Its corpus runs `publish()` only, which the new BD-073 split keeps valid.

## Requests applied (logs/P3_requests.md)

- The lead row for BD-313, and its repeat: APPLIED (see BD-313).
- The lead row for §48.9 (BD-063, BD-064, BD-066, BD-067): APPLIED. The named beads consume no state-agency row, and
  each now says so with a quote and a test. The per-row status went into the real consumers: BD-313, BD-073.3, BD-352,
  BD-220, BD-062 and BD-071.
- New rows appended for beads outside the slice:
  - BD-193 and BD-239: read BD-313's `Pending` status as unscorable.
  - BD-191, BD-193 and BD-240: the 601 release-withholding sentence.
  - BD-049: list BD-076 and BD-345 as consumers of the RFC 3161 port.

## Plan errors (quoted)

1. **§48.9 vs §49.8/§49.9 (the integrator flag, still open).** §48.9: "FORL ingests and uses them internally: they feed
   hindcasts, reliability priors, the crosswalk census and internal forecast questions." §49.8: "an `Analyze` on a `tu`
   row refuses `use_grant_missing`." §49.9 lists ""Internal only" read as permission to fit or use commercially" as a
   failure. The beads follow §49.8 and §49.9: no analysis use without a recorded `UseGrant`. §48.9's "the crosswalk
   census" also conflicts with §50.4: "A census input needs an `Analyze` grant (FE-37)."
2. **The 508 subcase for a quarantine-captured row.** §49.3: "If a grant exists but lacks the [action]" →
   `use_action_not_granted`. A `tu` row holds a `QuarantineCapture` grant {Fetch, Retain}, yet §49.8 says an `Analyze`
   on it "refuses `use_grant_missing`". The beads use `use_grant_missing` for analysis reads (§49.8, the BD-313 lead
   decision and BD-070.1). They keep `use_action_not_granted` for publishing rows whose grant lacks
   `RedistributeRaw` (BD-073, BD-073.1, BD-352).
3. **Census independence for Canada under the default.**
   - §50.4: "The seed is EIA-820, so the census must come from other programs" and "The census then comes from the
     granted inputs (GHGRP Subpart Y, TRI `EPA-15`, the CER roster `CA-19`, ECCC GHGRP-Canada and NPRI)".
   - §50.5: "Seed from the granted Canadian records: CER (`SRC:CA-19`), GHGRP-Canada and NPRI (the ECCC join below),
     and for Québec `NUM_SAGO`".
   - So the Canadian census and the Canadian seed share their sources.

## Questions for the lead

1. **The release refusal.** BD-073, BD-073.2, BD-073.3, BD-297, BD-352, BD-189, BD-190, BD-220 and BD-238 withhold a
   public release that has no current covering G-DATA-GUARD-01 Pass with 601 `gate_run_scope_mismatch`. This follows
   R2-29's activation precedent. §60.9's 601 owner is forl-vv; here forl-public raises it at release. Confirm, or assign
   a code.
2. **Canadian arm (b).** Under the default, BD-071 marks `SharedWithSeed` confirmations and BD-072 reports the count
   without changing the verdict (a DESIGN reading). Should arm (b) require a source independent of the seed, for
   example `CA-46` once granted?
3. **§48.9 erratum.** Should "uses them internally" read "uses them internally once a `UseGrant` with `Analyze` or
   `Fit` is recorded", in line with §49.8 and §49.9?
4. **Gym-ledger admission.** §10.2 makes `forecast_ledger` "the only decoder and admitter" for both axes. BD-073.4's
   lint is now scoped to `PublicQuestion` registrations. Which bead routes `Sim`-axis (`Slot`) registrations through
   `admit`?
5. **BD-220's public index.** It is computed over the publishable components only (FIRMS, NRC, EMIT), because VNF and
   the state rows are internal. Confirm this DESIGN reading.
6. **BD-220's priority.** It was raised from plan P2 to p0 in `br` because it blocks BD-242 (M2 exit, p0). Confirm, or
   prefer p1 with the exit's priority revisited.
