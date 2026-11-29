# P3 polish log, slice C02_s0_core (forl-types, store, runtime, registry, src, clock, wire, conformance, qty, events, stream, ledger, basis)

Reviewer: the C02 polisher agent. Inputs: BRIEF_POLISH.md (P3 specifics), BRIEF_P1_RULINGS.md, P1 rulings, errata and
owner files, P1 lead decisions (with the P2R decisions), `logs/P2R_rulings_R*.md`, `slices_p3.json`, snapshot
`snapshots/r4_P2R.json`, `bv --robot-insights` and `--robot-priority` restricted to the slice. Every write used
`br update --if-unchanged <updated_at>`; no conflict occurred. New descriptions are in `desc_P3/<ref>.md`.
`br dep cycles --json` is empty after the structural changes; `check_br.py --ids <slice refs + BD-043.1..3>` reports
0 errors and 0 failing descriptions.

Counts: reviewed 38 (the slice); changed 22 (18 slice beads plus 3 new children, plus WP-M0-02 for the split;
structural 4, substantive 10, marginal 8).

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-043 | forl-qty-tci | Split (task split, stage-2 conventions): about twelve deliverables, more than one session. BD-043 stays the integration step, blocks on BD-043.1/.2/.3, keeps its full plan acceptance and the `G-SUB-RESOLVE:qty` arm; consumers unchanged. Also: the 902 for an unknown field is the `forl-types` codec subcase `canonical_decode_rejected`, relayed (forl-qty is not a 902 raiser) | structural |
| BD-043.1 | forl-qty-1-spv3 (new) | `Quantity<D,B>`, `MeasureUnitId`, `Additivity` (113), conversion-law table, single §57.4 definition and generator, `fs_boundary` and confinement lint (direct) or dimension algebra (F-TOOL); test `bd_043_1`, e2e `bd_043_1_qty_core.sh`. Deps BD-281, BD-030; parent-child WP-M0-02 | structural |
| BD-043.2 | forl-qty-2-iijr (new) | `VolumeStage` four legal states, `VolumeBasis`/`Ideality`, `MeasurementMethod`, `MassMedium` (INV-QTY-08), `CapacityBasis` one encoding, `HeatingValueBasis`; test `bd_043_2`, e2e `bd_043_2_volume_bases.sh`. Deps BD-043.1, BD-030 | structural |
| BD-043.3 | forl-qty-3-cqn4 (new) | `Amount<U>`, `ElementVec`/`StepDelta` (102), money and the rounding API (INV-QTY-07), `RinGal`, `FailureFrequency`/`Probability` (FX-EDR-10), L-6; test `bd_043_3`, e2e `bd_043_3_amounts_money.sh`. Deps BD-043.2, BD-030 | structural |
| BD-029 | forl-types-id-g8v | The codec's 902 and 505 are now registered subcases with raiser `forl-types` (902 `canonical_decode_rejected`: unknown field, unknown version, trailing bytes; 505 `derived_id_mismatch`), because neither §60.9 Owner cell contains forl-types (INV-OWN-07 would fail). Principle 2, G02-7 precedent. Payloads, fixes, test `codec_refusal_subcases`, AC item, refusal-log fields and diagnosis added | substantive |
| BD-031 | forl-types-ref-dvd | Registers the two codec subcases with raisers, exits and `Fix::None { why }`; planted raises from forl-store and forl-qty fail INV-OWN-07; AC item and tests added | substantive |
| BD-033 | forl-runtime-22e | `JobBudget` gains the §58.5 per-root disk quotas (`scratch: ScratchQuota { build_ssd_bytes, big_scratch_bytes }`, names Guidance) that the same section says are "declared in the same budget"; overrun refuses 903 and writes nothing; parity check walks nested types; test `scratch_quota_charged`, e2e step and AC item | substantive |
| BD-045 | forl-wire-fah | `JobBudgetDecl` mirrors the scratch quotas and nested types (`RetryPolicyDecl`, `ScratchQuotaDecl`, names Guidance); planted nested drift fails; receipt records quotas; AC extended | substantive |
| BD-035 | forl-src-g8d | `sources.toml` typed parse placed in forl-registry (authored by BD-035 as schema owner, G02-15), so its unknown-field, unknown-version and bare-R5-id refusals are forl-registry's 902 `registry_load_rejected` (closes the [U] on the bare R5 id; BD-029's out-of-grammar-row rule); forl-src relays and never raises 902; token-parity test; AC item | substantive |
| BD-034.1 | forl-store-1-c4qe | Store decoders relay the forl-types codec subcases (forl-store is not a 902 raiser); store's own 505/506/502 unchanged; test `decode_refusals_relayed` | substantive |
| BD-059 | forl-ssfreeze-o4q | Guard predicate now requires OPEN-R1-04 as well as OPEN-OWN-18 (§62.1 quoted); payload names every missing ruling; test `r1_04_unruled_keeps_guard_closed`, e2e step 7, AC item | substantive |
| BD-060 | forl-clock-7oz | Owns the unowned §57.4 M0 `forl-types` additions (`CivilDate`, `PeriodCode`, `PriorityClass`, `StableId`, `EventKey`) and the calendar/priority row value types, so forl-clock keeps §60.3 deps `types, runtime`; DST-dependent rows refuse forl-registry's 902 `registry_load_rejected` (forl-clock never raises 902); Inputs bullet fixed (it cited BD-030, which lists these out of scope); tests `m0_time_types_goldens` (`forl-types --test bd_060_types`), `clock_deps_types_runtime_only`, `dst_row_refuses_902_registry_load_rejected`; e2e steps 6–7; label `crate:forl-types` | substantive |
| BD-291 | forl-timerec-0oq | DST 902 raiser stated (forl-registry, `registry_load_rejected`); arm test, e2e step and AC item for the planted 23-hour day; float-in-boundary 109 raiser stated (forl-clock) | substantive |
| BD-282 | forl-c0freeze-w46w | Opening AC notes that the freeze also needs OPEN-R1-04 (§62.1), matching BD-059's guard; stays deferred, `conditional:owner-ruling` | substantive |
| BD-030 | forl-types-time-w6l | Out-of-scope list names the M0 time additions and their owner (BD-060); Outputs to BD-060 updated | marginal |
| BD-032 | forl-registry-lrm | Priority P1 → P0: WK0, on the critical path (BD-034.1 waits on it), 21 direct and 493 transitive dependents, sibling crate beads all P0 | marginal |
| BD-034 | forl-store-tpn | "Eleven downstream beads" → twenty (13 plan beads + 7 children), Outputs gain BD-059, BD-158 and the copied-edge children; states the store defines no second durable encoding | marginal |
| BD-044 | forl-vcf-dtu | The 505 for a hook resolving to wrong bytes is raised by the forl-store CAS read (forl-qty is S0, no IO, not a 505 raiser) and relayed | marginal |
| BD-054 | forl-stream-6tr | Freeze-guard sentence: OPEN-R1-04 also required; the 304 is forl-store's, never this K1 crate's | marginal |
| WP-M0-02 | forl-wp-m0-02-js9 | Lists the BD-043 children, critical path and closing evidence for them | marginal |
| WP-M0-04 | forl-wp-m0-04-x9h | Scenario step 6: guard test with OPEN-R1-04, and the `bd_060_types` target | marginal |
| WP-WK0-02 | forl-wp-wk0-02-wem | Refusal background names the forl-types codec subcases and the JobBudget disk quotas | marginal |

## Beads reviewed and left unchanged

| Ref | br id | Reason |
|---|---|---|
| WP-M0-01 | forl-wp-m0-01-a8n | Consistent with BD-294/BD-295 and the JobBudget rule; no type or raiser issue |
| BD-034.2 | forl-store-2-5pi9 | Registry loader relays forl-registry's 902; 304 `freeze_without_ruling` with aliases; append-only; consistent |
| BD-052 | forl-basis-4om | K0, deps `types, qty`, no forl-claim import (resolved earlier); tests and logging complete |
| BD-053 | forl-isomer-c3z | P2 fits (no dependents); 911/914 raiser stated; tests complete |
| BD-055 | forl-origin-1sx | forl-stream, P1 fits (one direct dependent); property tests and logging complete |
| BD-079 | forl-dcreg-j6e | forl-registry schema, single 902 `registry_load_rejected` raise site; must not depend on forl-warrant; consistent |
| BD-125 | forl-ledger-lkzl | K3 deps `tankage, qty, claim`; production write refused 304 `freeze_without_ruling` through BD-059's store guard; consistent |
| BD-146 | forl-events-44ph | E deps `flowsheet, runtime`; event ordering through BD-149's queue; no layering finding |
| BD-208 | forl-conf-3iew | T crate; `fmine-lp` dev-only with check-deps rule; independent BLAKE3; consistent |
| BD-294 | forl-storerec-83w | G-STORE-01 arms, crash matrix, KILL-STORE-01, 505 `mid_log_corruption`; complete |
| BD-295 | forl-rtm0-zx4 | G-RT-01 M0 arm, KILL-RT-01 ledger, 919/903/904/905; complete |
| BD-304 | forl-emsrec-b02a | Gate owner forl-emissions matches test target `forl-emissions --test bd_304` (§66.9) |
| BD-306 | forl-hserec-viw5 | `ProcessSafetyEvent.unit: UnitId` is the process-unit id (correct after R2-15) |
| BD-373 | forl-hsepolicy-p3f2 | Test target forl-gym consistent with its WP; gate planted/honest pairs present |
| BD-375 | forl-p0rights-qb2 | 508 subcases per G02-23; rows decoded through BD-035; consistent with the BD-035 change |
| BD-376 | forl-stoich-wz9 | Integration step over its three children; ownership per G03-Q5 |
| BD-376.1 | forl-stoich-1-b05t | K0 deps `types, qty`; target `bd_376_1` |
| BD-376.2 | forl-stoich-2-g3g1 | Apportioner in forl-balance per G03-Q5 |
| BD-376.3 | forl-stoich-3-zmq0 | forl-balance owns the check, forl-stream raises 105 `molecular_realizability_failed` (§60.9) |

Priorities otherwise checked against `bv --robot-priority`: bv suggested lowering BD-043 to P2; rejected (M0 critical
path BD-281 → BD-043 → BD-044 → BD-290, 20 direct and 461 transitive dependents). BD-044 stays P1 (off the critical
path, 3 direct dependents, plan P1).

## Plan errors found (reported, not fixed)

1. §60.9 902 and 505 Owner cells vs §62.3 codec: §60.9 row "901–905 | … | runtime, wire, warrantd; 902 also
   forl-ingest" and "505 | digest_mismatch | … | store, matdb", while §62.3 makes the forl-types codec refuse unknown
   fields (902) and mismatched asserted ids (505). Erratum proposed: EDR keys rows 902 `canonical_decode_rejected` and
   505 `derived_id_mismatch`, raiser forl-types (WK0), as for 511 `strict_string_parse` (P1 G02-7).
2. §57.4 "forl-types — time" lists `CivilDate`, `PeriodCode`, `EventKey` (and needs `PriorityClass`, `StableId`) but
   no bead owned them: BD-030 put them out of scope while BD-060 cited BD-030 for them.
3. §60.3 forl-clock row "types, runtime" vs §60.7 "calendars (BD-060)", "priority (BD-060)" parsed by forl-registry:
   the typed rows must be S0 values forl-clock can name without forl-registry. Applied: row value types in
   forl-types. Alternative erratum (lead question 2): add `registry` to forl-clock's deps, as forl-workforce and
   forl-warrant list it.
4. §58.5: the `JobBudget` sketch has seven fields, but the same section says "Scratch on $BUILD_SSD and $BIG_SCRATCH is
   charged against mem_bytes-class disk quotas declared in the same budget". Erratum: add the quota field to the
   sketch (and so to `JobBudgetDecl`, §62.6).
5. §62.1 vs earlier BD-059 text: the lock needs OPEN-OWN-18 and OPEN-R1-04; the bead's predicate tested only
   OPEN-OWN-18 (bead fixed; no plan error, logged for traceability).

## Questions for the lead

1. Codec subcases: confirm 902 `canonical_decode_rejected` and 505 `derived_id_mismatch` (raiser forl-types) as the
   resolution of forl-types not being in either Owner cell, versus adding forl-types to the 902 and 505 Owner cells.
2. forl-clock deps: confirm the calendar and priority row value types live in forl-types (owned by BD-060, §60.3
   unchanged), or rule an erratum adding `registry` to forl-clock's §60.3 deps.
3. OPEN-R1-04's status record: BD-059's guard reads it from `registries/owner_rulings.toml`; BD-001 lists only
   OPEN-OWN-01..21. Request rows to BD-001 and BD-020 ask for the row (P3_requests.md); confirm the home.

## Requests appended to logs/P3_requests.md

- BD-290 (forl-qtyrec-vd1): `UnitId` → `MeasureUnitId` in the capacity single-encoding text, AC and test (R2-15).
- BD-001 (forl-own-qh0): an OPEN-R1-04 row in `owner_rulings.toml` for BD-059's guard.
- BD-020 (forl-lockadr-jwd): ratifier "role [U]" → the lead role (G01-Q9, already quoted in the bead); BD-059 unblocked.
- No row in P3_requests.md targeted this slice (the BD-090 row targets a bead outside this slice, and BD-029 already states what it asks).
