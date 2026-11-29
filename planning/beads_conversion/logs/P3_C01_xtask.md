# P3 polish: C01_xtask

Round P3, slice C01_xtask (45 refs from `slices_p3.json`). Focus: every lint has one owner, exits follow §69.7, command
names match the plan, and the lints enforce §60.3 layering. The binding rulings applied are BRIEF_P1_RULINGS principles
1–8, the P1 S1 rulings (G02-4, -5, -6, -28, -35, -44, -Q2; G01-Q13), P2R R1-5, R1-11, R1-13 and R1-54, and the P2R lead
decisions. No row in `P3_requests.md` targeted this slice. Descriptions are in `desc_P3/<ref>.md`; private helpers
(`c01_*.py`, `specs/*.py`) are in the session scratchpad.

## Lint ownership (one lint, one owner)

The full map is now BD-024's workspace-lint roster (lint id, rule, command, owner, phase online, what it feeds,
exit). `xtask lint all` runs the rows that are online and reads owner status from the tracker. An owner that is closed
while its command is absent is a finding; otherwise the row reads Pending. Owners added or confirmed this round:

| Lint | Command | Owner | Basis |
|---|---|---|---|
| L-1 direction and §60.3 declared deps | `xtask lint deps` | BD-023 | §60.5; principle 8 for `edge_not_in_crate_table` |
| L-2 formats (S0 performs no IO) | `xtask lint deps` | BD-023 | P3 ruling, principle 4 (had no owner) |
| L-3 caps, INV-RT-03, INV-TIME-06 | `xtask check-caps` | BD-042 | §60.5; INV-TIME-06 scope now concrete |
| L-4 confinement | `xtask lint deps` | BD-023 | P1 G02-5 |
| L-5 bans, L-10 one id | `xtask check-deps` | BD-025 | §60.5 |
| L-6 claims (INV-QTY-05) | `xtask check-claims` rule `L-6` | BD-043 (requested) | principle 4; §7.1 names `check-claims` |
| INV-RET-01 | `xtask check-claims` rule `INV-RET-01` | BD-046 extends (requested) | §7.1 verification column |
| L-7 lifts | `xtask lint` rule `L-7` | BD-176.1 | existing |
| L-8 determinism | `xtask check-libm` | BD-090 | existing |
| L-9 scope | `xtask check-scope` | BD-027 | P3 ruling, principle 4 (had no owner) |
| L-11 unsafe clause | `xtask lint unsafe` (Guidance name) | BD-021 | P1 G02-6 |
| L-11 admission (inventory, §59.6 tuple) | `xtask check-deps` extension | BD-039 | §60.5 L-11 |
| FE-35 sole implementation | xtask rule | BD-376.2 (requested) | principle 4; P1 S2 G03-Q5 |
| L-GATE, L-PRED registry form | `xtask check-forl-claims` | BD-086 | P1 G02-28; P2R R1-11 |
| L-GATE, L-PRED snapshot form | `xtask beads lint` | BD-036.2 (delegates once BD-086 lands) | P1 G02-28 |
| §65.4 lints 1–5 and 7; ratchet | `xtask check-forl-claims` | BD-088 | existing |
| licence | `xtask check-licence` | BD-092 | P2R R1-54 |
| archive verify | `xtask archive verify` | BD-038 | §69.7 exception |

## Beads changed

| Ref | br id | Change | Class |
|---|---|---|---|
| BD-023 | forl-cratesreg-e50 | Takes L-2 in three halves: (a) no `io = true` crate upstream of S0; (b) no fs/net/process/env/stdio in S0 non-test code; (c) codec traits and `Digest32` only in forl-types, frames and receipts only in forl-wire. Adds the §60.3 declared-deps check (`deps`/`late_deps` rows; L-1 subcase `edge_not_in_crate_table`, principle 8), the §69.7 exit mapping, a full owner list in Out of scope, new consumers, AC, unit tests, e2e steps 4–7, logging and failure modes | structural (scope) |
| BD-024 | forl-milest-npx | Adds the workspace-lint roster table and its rules (one owner; extensions never fork; `lint all` reads tracker state; exit aggregation 5 > 2 > 6 > 8 > 0; G-WS-01 = `xtask lint all --gate G-WS-01` with the roster digest). States the WK0 online set. Replaces the stale "reported to the lead" with ruling G02-4. Adds the list of non-lint xtask commands, `check-claims` row citations (§7.1), tests `lint_roster_one_owner`, `lint_roster_owner_closed_without_command`, `lint_all_exit_aggregation`, `g_ws_01_online_set_wk0` and `roster_exceptions_named`, and e2e steps 5–7. New edge BD-024 → BD-025 | structural (dep, scope) |
| BD-027 | forl-loc-0dx | Takes L-9 `xtask check-scope`: a `charter` block in `CONTRACT.md`; each module maps to exactly one family; `forbid_imports` covers re-exports; cross-crate edges stay L-1's; §69.7 exits. Removes "not this bead". Adds BD-129 as the extender of the charter data, AC, six unit tests, an e2e step and a failure mode. Notes split candidate BD-027.1 (Guidance) | structural (scope) |
| BD-042 | forl-rt01-p24 | The INV-TIME-06 rule becomes lexical over a fixed scope: K crates, `forl-clock`, and modules that BD-090 tags C0/C1; S1 supervision is exempt. Adds §69.7 exits for `check-caps`, a BD-090 input (new edge BD-042 → BD-090), BD-023's crate rows, consumers BD-024/030/033/060/183.1/277.1, two AC items, tests `inv_time_06_scope`, `inv_time_06_alias` and `check_caps_exit_codes`, e2e and logging fields | structural (dep) |
| BD-021 | forl-ws-u4g | Turns the L-11 unsafe clause (P1 G02-6) into a standing lint over every `forl-*` crate (main workspace and islands) and xtask: it requires an inner `#![forbid(unsafe_code)]` and fails `deny`, `cfg_attr` and `allow` forms; exits 0/8/2/5. Adds consumers BD-024 and BD-039, AC, three tests and an e2e step | substantive |
| BD-025 | forl-deny-fdz | Exits per §69.7, with BD-039's 901 relay as the named exception. Out of scope names BD-021 and BD-024. Adds consumers BD-080 (G03-Q8) and BD-024, an AC item and an `exit_codes` test. Replaces the stale L-11 lead note with ruling G02-6 | substantive |
| BD-039 | forl-resolve-2rl | Replaces the stale runtime-clause Guidance and "reported to the lead" with ruling G02-35 (BD-281.1 runs the four clauses on this bead's candidate lock). States the `check-deps` extension (`L-11:inventory`, `L-11:admission_tuple`) and the 901 relay exception (lead question). Cites BD-021 for the unsafe clause. Adds consumers BD-281.1 and BD-024 | substantive |
| BD-036.2 | forl-beadimp-2-fedl | Replaces the stale note with ruling G02-28: a single implementation, delegating L-GATE/L-PRED to BD-086 once `gates.toml` exists, with the snapshot form kept as a parity fixture (a disagreement exits 8; Pending until BD-086, as a run-time input). Adds exits per §69.7 (2/5/6/8), two AC items, and tests `snapshot_registry_parity` and `exit_codes` | substantive |
| BD-036.3 | forl-beadimp-3-lfcf | `GateRunRef`, `ReceiptPredicate` and `GateRecord` become a WK0 mirror of BD-086's forl-vv types (P2R R1-11) with FE-41's exact field set, the same encoding and a parity test (G02-44 pattern). The mirror is retired when BD-086 lands. Adds BD-086 as a run-time input, an AC item and the test `gaterunref_mirror_parity` | substantive |
| BD-028 | forl-fsleaf-eud | Corrects the exit codes. It used exit 4, which §60.9 assigns to `work_budget_exhausted`; now a missing toolchain or unreadable checkout exits 5, and a writable or dirty tree exits 8 (digest mismatch). States the §69.7 verifier discipline | substantive |
| BD-296 | forl-rightsrec-yjzb | Renames the xtask test target `bd_296_gen_appendix_i` to `bd_296` (crate convention). States `xtask gen-appendix-i` exits per §69.7 (8 on drift; 2/5/6), separate from the gate's forl-vv refusals | substantive |

Edges added from slice beads, both acyclic (checked with `c01_anc.py` before adding):
- `br dep add forl-milest-npx forl-deny-fdz` (BD-024 → BD-025);
- `br dep add forl-rt01-p24 forl-detcls-xlte` (BD-042 → BD-090).

`br dep cycles --json` returns count 0.

## Beads reviewed and left unchanged

- WP-WK0-01: the epic header and owner set are consistent; the e2e path follows the `wp_` convention other WPs use.
- BD-001: owner ratification bead (human profile); no lint or exit surface; priority P0 kept (WK0 root).
- BD-002: archive store; registered 505/506/902/919 rows, and it cites BD-289 and BD-038.
- BD-003, BD-004, BD-005, BD-006, BD-007, BD-009, BD-010, BD-011, BD-012: archive captures; exits use registered
  505/506/511/514/902/919 subcases with the right exit classes; the `xtask --test bd_<nnn>` targets and `archive`
  profile are consistent.
- BD-008, BD-008.1, BD-008.2: the HIFLD split is already in place; the parent and children are consistent.
- BD-013: G-DATA-SNAP-00 gate bead; cites BD-038 and BD-289.
- BD-014, BD-015: forecast registration; `forecast` profile; no lint surface.
- BD-016, BD-017, BD-018, BD-019, BD-342: outreach and human-act beads; `human` profile, roles only.
- BD-020: lock-ADR drafts; anticipated refusals name their later owners; it emits none itself.
- BD-022: `xtask lint close-reasons` already exits per §69.7 (G02-Q2) and shares its rule table with the RGR lane.
- BD-026: CI lanes; 919 is forl-runtime's registered refusal (exit 2).
- BD-036: the parent already cites ruling G02-28 and BD-036.1's abort exits.
- BD-036.1: importer abort exits already per §69.7 (G02-Q2).
- BD-037: `xtask lint wip`; exits 0/2/5 already stated with ruling citations.
- BD-038: the archive verifier exception and the 902 relay are already stated (P2R R1-5, erratum row 26).
- BD-041: monitor; runtime refusals with their registered owners.
- BD-281, BD-281.1: refusals 901/903/904/905/919 are runtime, raised by their registered owners; G02-35 is already
  in place.
- BD-289: `xtask archive copy`; registered 505/506 subcases (G01-Q13).

## Priorities

`bv --robot-priority` (restricted to the slice ids) suggested lowering BD-001, BD-021 and BD-281 from P0 to P2. All
three suggestions were rejected. These are WK0/M0 critical-path roots at depths 82–89, BD-281 is an articulation point
in `--robot-insights`, and the plan's priority is P0. `--robot-suggest` returned only keyword noise (archive siblings,
`phase:m0` labels). No priority was changed.

## Granularity

- BD-024 (milestone lint, roster runner and G-WS-01) and BD-027 (LOC budgets, bead-size lint and `check-scope`) are
  each at about three deliverables, and neither is split. BD-027 records that `check-scope` would become BD-027.1 under
  WP-WK0-02 if it grows (Guidance).
- No other slice bead is over size.

## Requests appended to `P3_requests.md` (13 rows)

- **L-2 owner:** BD-029 and BD-032 cite BD-023 as the L-2 owner, with the edges BD-029 → BD-023 and BD-032 → BD-023
  (both acyclic, checked). BD-030, BD-031, BD-060 and BD-079 cite the owner with no edge.
- **INV-TIME-06:** BD-030, BD-033, BD-060, BD-183.1 and BD-277.1 cite BD-042 as the owner of `check-caps` and the
  INV-TIME-06 rule.
- **`check-claims`:** BD-043 owns rule L-6 and creates `xtask check-claims`; BD-046 extends it with rule INV-RET-01.
- **FE-35:** BD-376.2 owns the sole-implementation lint.
- **L-9:** BD-129 cites BD-027 as the `check-scope` owner, declares the checker/backend families, and adds the edge
  BD-129 → BD-027 (acyclic).
- **Roster citations:**
  - WP-M1-04 and WP-WK0-02 cite the roster.
  - BD-090 states the `check-libm` exits and the new tag consumer.
  - BD-092, BD-086 and BD-088 cite their roster rows and the §69.7 exception gap.
  - BD-176.1, BD-147, BD-045 and BD-031 cite their roster rows.

## Plan errors (reported, not fixed)

1. **§69.7 names one exception but the plan has more.**
   - §69.7 (`13_partX.md:1280`): "xtask lints and the bead importer exit with §60.9's exit meanings and no
     `FORL-REF` code: 2 malformed input, 5 unreadable input, 6 ambiguous match, 8 a lint finding or digest mismatch.
     The `xtask archive` verifier (BD-038) is the exception".
   - Other sections give xtask lints registered codes:
     - `12_partIX.md:246`: "`xtask check-licence` plus the pack rights fields (FE-09, FE-23) | 508/512";
     - `12_partIX.md:1645`: "`check-licence`, 508/509/512";
     - §60.5 L-11 (`12_partIX.md:827`): "a changed tuple at an unchanged version refuses 901";
     - §65.4 lint 4: "No row is `Green` with an `[R]` oracle not yet promoted by G-VV-RGO-03 (601)".
   - Ruling G01-Q13 also has `xtask archive copy` (BD-289) raise 505/506 subcases.
   - Proposed erratum: §69.7 names each exception (archive family, `check-licence`, the `check-deps` 901 relay, and
     `check-forl-claims` 601/602). Every other xtask check stays on 2/5/6/8.
2. **§60.5 lints with no implementing bead.** §60.5 lists L-2 (formats), L-6 (claims) and L-9 (scope), but no §72 bead
   row implements them. Each is assigned under principle 4 (see the ownership table).
3. **BD-028 exit 4.** BD-028 used exit 4 for an environment defect, but §60.9 gives 4 to `work_budget_exhausted`. It is
   corrected in the bead; no plan text is involved.

## Questions for the lead

1. Confirm the §69.7 erratum above, and that the exceptions the roster names are the complete set.
2. Confirm the binding reading in BD-024 that G-WS-01 covers every §60.5 lint that is online at each milestone (at
   WK0: L-1, L-2, L-4, L-5, L-10, L-11 unsafe and the milestone lint), with `arm: None`.
3. Confirm the §60.3 "FORL deps" column as a lint input: an edge not in the crate table fails as L-1
   `edge_not_in_crate_table` (principle 8).
4. Confirm the principle-4 assignments: L-2 → BD-023, L-9 → BD-027, L-6 → BD-043 (creating `check-claims`, which
   BD-046 extends) and the FE-35 sole-impl lint → BD-376.2.
5. Confirm BD-036.3's xtask-local mirror of `GateRunRef`/`ReceiptPredicate` as a WK0 seam under P2R R1-11, with a
   parity test and retirement when BD-086 lands.

## Checks

- `python3 planning/beads_conversion/check_br.py --ids <45 slice refs>`: errors 0; descriptions checked 44, failing 0.
  The warnings are pre-existing extra-edge notices.
- `br dep cycles --json`: count 0.
