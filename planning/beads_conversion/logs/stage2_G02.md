# Stage 2 log · G02 (WP-WK0-02, WP-M0-01, WP-M0-02)

Elaborator G02. All descriptions in `planning/beads_conversion/desc_r1/`, applied with `br update --description-file`
and `--acceptance-criteria "$(extract_ac.py …)"`. No plan file, `.beads/` file or other file was edited or deleted; no
git. Work was split across four forks (A: BD-021..027; B: BD-028..032; C: BD-033, BD-034, BD-035, BD-375, BD-038;
D: BD-036, BD-037) and the main thread (WP-M0-01, WP-M0-02 beads and the three WP epics). A fifth fork (E) could not
be spawned (concurrent subagent limit); its beads were done on the main thread.

## Per-bead lines (non-empty lines written)

| BD | br id | lines | children created | structural changes |
|---|---|---|---|---|
| BD-021 | forl-ws-u4g | 178 | 0 | none |
| BD-022 | forl-beadpol-gug | 164 | 0 | none |
| BD-023 | forl-cratesreg-e50 | 179 | 0 | none |
| BD-024 | forl-milest-npx | 179 | 0 | none (gate bead: G-WS-01) |
| BD-025 | forl-deny-fdz | 140 | 0 | none |
| BD-026 | forl-ci-ao7 | 164 | 0 | none (decides KILL-VV-COST) |
| BD-027 | forl-loc-0dx | 144 | 0 | none |
| BD-028 | forl-fsleaf-eud | 198 | 0 | none |
| BD-029 | forl-types-id-g8v | 184 | 0 | none |
| BD-030 | forl-types-time-w6l | 176 | 0 | none |
| BD-031 | forl-types-ref-dvd | 211 | 0 | none |
| BD-032 | forl-registry-lrm | 188 | 0 | none |
| BD-033 | forl-runtime-22e | 286 | 0 | none |
| BD-034 | forl-store-tpn | 173 | 2 | split: stays task as integration step; blocks on BD-034.1 and BD-034.2 |
| BD-034.1 | forl-store-1-c4qe | 219 | — | new child (log core); parent-child to forl-wp-wk0-02-wem; blocked by BD-033, BD-032 |
| BD-034.2 | forl-store-2-5pi9 | 199 | — | new child (projection layer); parent-child to WP epic; blocked by BD-034.1, BD-033, BD-032 |
| BD-035 | forl-src-g8d | 265 | 0 | none |
| BD-375 | forl-p0rights-qb2 | 219 | 0 | none |
| BD-036 | forl-beadimp-rwg | 135 | 3 | split: stays task as integration step; blocks on BD-036.1, .2, .3 |
| BD-036.1 | forl-beadimp-1-wqm1 | 174 | — | new child (parser, two-pass import); parent-child to WP epic; blocked by BD-022, BD-027 |
| BD-036.2 | forl-beadimp-2-fedl | 151 | — | new child (pre-import lints); blocked by BD-036.1, BD-022, BD-027 |
| BD-036.3 | forl-beadimp-3-lfcf | 165 | — | new child (delivery semantics, branch replays); blocked by BD-036.1, BD-036.2, BD-022, BD-027 |
| BD-037 | forl-wip-kr2 | 177 | 0 | none |
| BD-038 | forl-arcverify-jg8 | 225 | 0 | none (gate key G-DATA-SNAP-00:00b) |
| BD-294 | forl-storerec-83w | 229 | 0 | none (G-STORE-01, KILL-STORE-01) |
| BD-039 | forl-resolve-2rl | 195 | 0 | none |
| BD-040 | forl-ftool-gt9 | 164 | 0 | none (conditional; status and labels untouched) |
| BD-281 | forl-coresel-ybt | 191 | 0 | none (G-SUB-RESOLVE, INT-AS-001, KILL-FLG-01) |
| BD-295 | forl-rtm0-zx4 | 202 | 0 | none (G-RT-01:M0, KILL-RT-01) |
| BD-041 | forl-gcemon-8xu | 120 | 0 | none |
| BD-042 | forl-rt01-p24 | 143 | 0 | none (INV-RT-03) |
| BD-043 | forl-qty-tci | 241 | 0 | none |
| BD-044 | forl-vcf-dtu | 152 | 0 | none |
| BD-045 | forl-wire-fah | 168 | 0 | none |
| WP-WK0-02 | forl-wp-wk0-02-wem | 104 | — | epic description replaced |
| WP-M0-01 | forl-wp-m0-01-a8n | 86 | — | epic description replaced |
| WP-M0-02 | forl-wp-m0-02-js9 | 60 | — | epic description replaced |

Totals: 29 plan beads, 5 children (BD-034.1, BD-034.2, BD-036.1, BD-036.2, BD-036.3). No test beads (`.t1`) were
added: every WP gate has a producing bead that runs it end to end (BD-024 G-WS-01, BD-028 leaf receipt, BD-038
G-DATA-SNAP-00:00b, BD-294 G-STORE-01, BD-281 G-SUB-RESOLVE/INT-AS-001, BD-295 G-RT-01:M0, BD-042 INV-RT-03, BD-043
for the qty arm). No plan dependency was removed or redirected. `br dep cycles` reported 0 cycles after each split.

## Plan inconsistencies and handling

WP-WK0-02 (forks A–D):
1. KILL-VV-COST phase: §67.2 says "M1+", the §70.17 kill-decider table says "KILL-VV-COST | WK0 | BD-026". BD-026
   measures from WK0; the trigger binds from M1; at WK0 the decision is NotFired or Pending.
2. BET-VV-04 is cited ("Nightly > 32 core-hours (BET-VV-04)", §67.2; §69.2 OPEN-OWN-16) but §3 has no BET-VV-04 row.
   Flagged in BD-026.
3. BD-089's cell says "Balance guards, refusal lint, deps lint and close-reason lint run per PR", but BD-022 is not
   its ancestor; BD-325 records G-VV-RGR-08 with neither BD-022 nor BD-037 as ancestor. No edges added (outside G02).
4. G-WS-01 "from commit 1" (§60.5, §66.9) while its producer BD-024 follows BD-021 and BD-023: first `GateRunRef` at
   WK0 by BD-024, then on every merge.
5. L-4 (`xtask lint deps`, INV-RT-02's verification, §58.8) has no owner bead; carried in BD-023's scope.
6. L-11's `#![forbid(unsafe_code)]` check has no owner bead; added to BD-021's skeleton acceptance, BD-025 flagged as
   possible home.
7. §60.9 owners: 511 → forl-ingest and 109 → forl-clock, but BD-029/BD-030 raise them from `forl-types` before
   BD-031; typed errors carry the registered code, BD-031's INV-OWN-07 lint reconciles.
8. No refusal code for the run-time cross-axis / cross-world as-of refusal (§9.1, §12.9, §57.4 "refuses at run
   time"); none invented; open question in BD-030.
9. §60.9 has no family-default exit table (508, 509, 512 bold 7; 513, 514 plain 7); BD-031 writes a derived reading.
10. `RefusalRow` sketch vs rows: "the one crate that raises it" vs multi-owner rows; `Subcase` lacks an owner field;
    rows use `Fix::None { why }` but `FixKind` has no `None`. BD-031 defaults to a per-subcase owner override, flagged.
11. `NoAuthorityFlags`: §41.2 "zero-sized" vs R4-9 "plain data struct, five hard-false fields"; Guidance only.
12. BD-028 needs `forl.receipt.v1` at WK0 before BD-045 (M0) defines it.
13. `RightsLabel` (§28.10) and S0 `WorkMeter`/`Stop`/`WorkUnits` (§58.3) appear in the `forl-types` row with no bead;
    BD-033 adds `WorkMeter` if missing; `RightsLabel` flagged (BD-034 needs it at WK0).
14. `fix_routes.toml`/`verbs.toml` (BD-196/BD-339, M1) arrive after BD-031's route check (fixtures at WK0).
15. Sources schema owner: §60.7 lists `sources (BD-048, M0)`; §49.2 says `forl-src` (BD-035, WK0) is the only writer
    and BD-375 (WK0) writes rows. BD-032's cell lists fix routes under BD-196 only; §60.7 says BD-196/BD-339.
16. INV-SP-06: §9.9 `available ≥ collected`; §24.11 adds `≥ valid start`; BD-030 enforces the stronger chain.
17. 312 key: EDR table "deployment cap and ceiling" vs R1 `grant_exceeds_doa`; elided keys 301–313, 401–408 filled
    from R1 §3.5 as §60.9 cites.
18. BD-028: no full 40-hex form of f2cc89fb85; unclear whether a dev-pin or `fs-eproc` failure fails the closure.
19. 719 owner "forl-arena" (M1) but BD-033 must refuse 719 at WK0; raised from forl-runtime, flagged.
20. Seed tree home: §58.1 "Philox seed tree" in forl-clock vs §60.3/§61.5 in forl-runtime; §60.3 followed.
21. `publishable_public(&self, lane: EvidenceLane, guard: &PublicationGuard)` in forl-src (S1) needs types homed in
    forl-claim (K) and forl-public (V), which §60.2 forbids; S0 guard trait as Guidance only.
22. G-DATA-RIGHTS-01 "(a)–(h)" (§66.3, BD-296) vs §49.8 arm "(i) Affirmative use grants"; BD-035 supplies (i)
    fixtures; denominator flagged.
23. BD-375 liveness "508 `use_grant_missing`" on undetermined ST-25 vs §49.3 rule 1 (`use_action_not_granted` when the
    row holds the quarantine grant); test uses a tenant other than the quarantine grantee.
24. "WK0-10" names both the DOE SPR capture (§49.8, App. I) and STB EP 724 (§48.17); BD-038 refers to BD-012's capture
    by bead id.
25. ASY-12's statutory basis needs BD-012's terms-page capture, which is not BD-375's ancestor; no edge added.
26. BD-013 "Produces G-DATA-SNAP-00:00a" yet "links the separately re-hashed arm 00b receipt" while BD-038 (00b)
    depends on BD-013: 00b receipt appended to BD-013's record without rewriting; BD-280 joins them.
27. BD-036 cell "exercise gate evidence with the M0 verification slice" with no edge to BD-086: treated as a later
    execution instance; WK0 close uses fixture `GateRunRef`s and the pinned snapshot.
28. §71.2 rule 4 "L-GATE (BD-086) checks every canonical gate…" vs BD-036 "Validate phase coverage (L-GATE) … before
    import": BD-036.2 runs the snapshot form; the registry form stays with BD-086.
29. §70.2 "alloc(b,t) = agent-hours plus compute" mixes units; BD-037 reports per kind plus a combined share under a
    declared conversion (Guidance).
30. §72.3 `wip` profile is close-based while FE-41 measures allocation; both logged, closes as diagnostic columns.
31. BET-18 (§3) "> 25% … while an M0 gate is open" vs §70.2 and BD-037's cell without the condition; BD-037 writes
    the signal above 25% and records an M0-gate-open flag.
32. EDR DL-08 is cited by BD-036 but its content is not in the plan; marked [U].

WP-M0-01 (main thread):
33. BD-294's gate owner `forl-store` (§66.9) is not in WP-M0-01's owner set (forl-runtime, xtask); §71.2 rule 1: "header
    amended, never code moved". Noted in the WP epic.
34. §62.3 "refuse to open, exit 8" for mid-log corruption names no refusal code; BD-294 uses the exit and lists 505 as
    the candidate, flagged.
35. G-SUB-RESOLVE predicate (§66.2) "Lost response, drain with finalizers, cancellation and no stale publication are
    tested", but no `forl-runtime` producer (BD-033) is among BD-281's ancestors. BD-039 carries a locked smoke of the
    asupersync 0.7.0 API as Guidance; BD-281 flags it.
36. §66.9's G-RT-01 row "Run all three cancellation schedules in §58.8" is written for `SolverRegion` (INT-cc3-10),
    which exists only at M1; BD-295 records them as BD-311's (M1 arm).
37. BD-295's "M0 bridges" depend on BD-099 (not an ancestor); bridges not installed at run time read NotApplicable
    (INV-VV-06).
38. BD-041's upstream-notes source is "[U: source]"; kept [U]; the job records the source as unconfigured until named.

WP-M0-02 (main thread):
39. WP-M0-02's gate "G-SUB-RESOLVE (qty arm)" has no gate key on any bead (BD-043 exports none); BD-043's direct/F-TOOL
    acceptance carries it; WP epic Success Criteria records it beside BD-281's record.
40. `FailureFrequency` (alias `HazardRate`) is in the §60.3 `forl-qty` row, but no bead names it and INV-INTEG-06
    (§21.13) says "M1 (type)"; left out of BD-043's scope, flagged.
41. §57.4 defines `HeatingValueBasis` and `RinGal` while §57.9 "Ships" places HHV/LHV and `RinGal` at M1; deferred.
42. INV-QTY-03 cites refusals "113, 112", and 112 is `bare_grade_name` (forl-assay); BD-043 raises 113, flags 112.
43. §20.1 "Public MPMS equations ship" vs OPEN-QTY-01 default "Ship none as 'standard'"; BD-044 ships public
    equations only as `NonCustody` results.
44. §62.6's `ReproducibilityReceipt` has no job-budget field, but BD-045's acceptance and the §72.3 `receipt` profile
    require one, and `JobBudget` is an S1 (`forl-runtime`) type while `forl-wire` is S0 (deps: types). BD-045 carries
    an S0 budget declaration (Guidance).
45. `EvidenceLane` (forl-claim, K, §7.5), `EligibilityScope` (§65.2) and `GateRunRef` (§66.1) appear in the S0 receipt;
    handled as wire DTOs validated by their owners (Guidance).
46. The success variant of `QualifiedOutcome` is not named in the plan (§56: "B3's … unchanged").

## Open questions for the lead
- Who names the orchestrator "named in `AGENTS.md`" for BD-026 (no project AGENTS.md; DSR adoption is [U])?
- Planned LOC numbers from kLOC ranges: midpoint, upper bound, or ruling? Exit codes for xtask lint failures and
  importer aborts (not fixed by the plan)?
- Refusal code for the run-time axis/world mismatch; family-default exits (513, 514); `Subcase` owner field and
  `Fix::None` variant; 312 key; owner of 719 at WK0.
- Owners of `RightsLabel` and `WorkMeter`/`Stop`/`WorkUnits` in `forl-types`; owner of the sources schema at WK0.
- BD-028: full hash of f2cc89fb85; effect of a dev-pin or `fs-eproc` failure; may it use `forl.receipt.v1` early?
- Guard types for `publishable_public`; whether arm (i) counts in G-DATA-RIGHTS-01; 508 subcase for BD-375; whether
  BD-375 should depend on BD-012; refusal codes for a freeze without its ruling and BD-038 verifier outcomes.
- Where per-scope execution instances live in `br`; the allocation-log source for BD-037; BD-036 has no §70.17 exit
  row and no dependents: intended?
- Should a `forl-runtime` bead (BD-033) feed G-SUB-RESOLVE's runtime clauses (item 35)?
- Mid-log corruption refusal code (item 34); a separate gate key for the qty arm (item 39); `FailureFrequency` owner
  (item 40); job-budget field in `forl.receipt.v1` (item 44).
