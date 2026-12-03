# BD-024: milestone manifests, `xtask lint milestone`, the workspace-lint roster and G-WS-01

Bead `forl-milest-npx`. The work is implemented and its evidence is below, but the bead is **not closed**. BD-023
(`forl-cratesreg-e50`) and BD-025 (`forl-deny-fdz`) block it. They first waited on BD-021's aarch64 week-1 receipt;
BD-021 closed on 2026-12-03, and both are still open. `br` refuses to claim BD-024 while they are open, and the bead
stays open until they clear (§72.2 rule 3). The first `GateRunRef` (2026-12-01) had no predicate digest, because the
registered gate row did not exist yet. The second, at `25f1337` (2026-12-03, below), carries the digest registered in
`registries/gates.toml`, and `xtask lint gate-ref` accepts it. Its verdict is still `pending`, because the owners of
six of its seven rows are not closed. It does not claim a pass.

## What was built

- **`registries/milestones.toml`**, transcribed from §60.4. It has nine milestones: WK0, M0, M1, M2-PILOT, M2-PUBLIC
  and M3–M6, each with its §70.2 ordinal. For each it lists the crates created and the features enabled, as
  `crate/feature` pairs. These cover §60.4's features on earlier crates, the late edges made features, the `vv-mN`
  V&V sets, and the M2-PILOT-only `forl-recon/rcn0-parity`. The file also holds one coupling rule: at M5,
  `forl-world/regional-market` requires `forl-market/regional-market` (X2 #26). `current = "WK0"` is the phase source
  for `lint all`.
- **`xtask lint milestone`** (`xtask/src/milestone.rs`) runs three checks, each with a stable rule id:
  1. *The registry cross-check.* It compares `milestones.toml` with `registries/crates.toml`: a crate's first phase,
     each feature's phase, a feature enabled before its crate exists, and the couplings. Rules `milestone/crate-*`,
     `milestone/feature-*` and `milestone/coupling`.
  2. *The closure of each milestone, read from the workspace manifests.* A normal or build edge to a crate created
     later fails (`milestone/closure-edge`), unless it is optional and no enabled feature turns it on. A feature of a
     later milestone fails (`milestone/feature-edge`) when anything requests it: any edge (dev edges included, which
     is how the `vv-mN` sets are checked), a default set, or another feature. Each finding names the milestone, the
     from crate, the to crate, and the feature and phase that would gate it.
  3. *The WK0 isolated build (`--build`).* It runs `cargo build --locked -p` on exactly the six WK0 crates, using the
     actual code. Any other FORL crate compiled is a finding (`milestone/wk0-build-closure`). The build's receipt is
     printed as a `wk0_build` line.
- **The workspace-lint roster** (`xtask/src/roster.rs`, `ROSTER`) is transcribed from the bead's table: 27 rows, each
  with the lint id, rule, command, owner bead, phase, the gates it feeds and its exit mapping. `xtask lint --list`
  prints the roster with each owner's tracker status and runs the one-owner check, which flags:
  - a duplicate lint id;
  - a missing §60.5 id from L-1 to L-11;
  - an owner that is closed while this binary does not implement its rule;
  - an exception code on a row whose owner is not one of the five named exceptions;
  - a named exception whose rows record no code.
- **`xtask lint all [--gate G-WS-01]`** runs every online row once, as a child of this binary. A row is online when its
  phase has started and the binary implements its rule (`cli::IMPLEMENTED`). The aggregate exit is 5, then 2, then 6,
  then 8, then 0. Any other exit counts as 2, never as a pass. A row whose owner is not closed is reported `pending`,
  never `pass`. A FORL-REF code printed by a row that is not an exception fails that row. With `--gate G-WS-01` the
  run writes the `GateRunRef` (FE-41):
  - the gate and `arm: null`;
  - the predicate digest, taken from `registries/gates.toml` when it exists and `null` with a pending note otherwise;
  - the scope: the source-tree digest and the members;
  - the configuration: the roster digest, the online ids, file digests and `rustc -vV`;
  - the inputs: each command's exit and stdout digest, plus the WK0 build receipt;
  - the window, the revision, the exit and the verdict.

  `xtask lint gate-ref FILE` checks a `GateRunRef`'s digest against the registered row (exit 8 on a mismatch).
- **A registry correction**, which is BD-023 data. `registries/crates.toml` gave `forl-types/verify-core` phase M1.
  `forl-types` defines `verify-core` and enables it by default from WK0 (`domain-types = ["verify-core"]`), and §60.4
  schedules no phase for it. The M1 date was my BD-023 inference from forl-verify, the M1 crate that adopts it. Its
  phase is now WK0, and `milestones.toml` enables it at WK0. Without this change the live workspace fails its own
  closure at WK0 and M0.
- **Fixtures** (`tests/fixtures/bd_024/`, written by `make_fixtures.py`): 21 milestone cases (15 planted, 6 honest) and 10 G-WS-01 cases (9 planted, 1 honest), written as 31 fixture workspaces with `cases.json`, which records each case's exact expected findings, failing rows and exit.

## The run

| Field | Value |
|---|---|
| Source | commit `6985dfd646fa367eae674337d4c8ff19499cb226`, lockfile BLAKE3 `2636411b…2c43` (the BD-021 lockfile, unchanged) |
| Host | rch worker `ovh-a`, `x86_64-unknown-linux-gnu`, `rustc 1.100.0-nightly (908501772 2026-08-30)` (`nightly-2026-08-31`) |
| Budget | 2 cores, 4 GB, 30 min declared |
| Gates in the same job | `cargo fmt --all --check` 0; `cargo clippy -p xtask --all-targets -- -D warnings` 0; `cargo test -p xtask` 0 (240 tests: 33 unit, and 11, 47, 45, 44, 50 and 10 in `bd_021`, `bd_022`, `bd_023`, `bd_024`, `bd_025` and `bd_028`); `xtask lint deps` 0; `xtask lint unsafe` 0 |
| Tracker export | `.forl-rch-inputs/issues-bd024-gate15.jsonl`, a copy of `.beads/issues.jsonl` (rch never sends `.beads/`), BLAKE3 `e602fbc2…5483`. It is the roster's source of owner status and is recorded in the `GateRunRef` |
| `test_output.txt` | `cargo test -p xtask --test bd_024`: 44 passed, 0 failed. BLAKE3 `386f47c6808bfa22f525e975243a1f6862a1ca70e743cba9aa00065b4e93cd73` |
| `gate.jsonl` | `scripts/e2e/bd_024_milestone_closure.sh`, steps 0–8, 37 lines, every one exit 0. BLAKE3 `669da5150cb80e41ce8e80148e6d088cfe1f96203247abaf9495161ad02e985e` |
| `milestone_report.jsonl` | `xtask lint milestone --build` on the live workspace: 0 findings, exit 0. BLAKE3 `bc30e4ff58defd0df2c1d3c2632ea960a4840bfed9d825668c4a715ba6722768` |
| `roster.json` | `xtask lint --list`: 27 rows, 0 roster findings. BLAKE3 `19f0fb336fbb2019948e9089ac37a52f27129dadb53cbb2a8d3efda780b7f211` |
| `lint_all.jsonl` | `xtask lint all --gate G-WS-01` on the live workspace. BLAKE3 `d5bce8ccca15bd5c586028f681fe2a6818b6ae60732aada6c20799957857eb18` |
| `gate_run_ref.json` | The G-WS-01 `GateRunRef`: revision `6985dfd`, exit 0, verdict `pending`, predicate digest `null`. BLAKE3 `f27e2d7344e6af6f343789e732ce5c201f9e27b1478f993cc97a5b3ecb1a1228` |

`6985dfd` was committed before this run, and was pushed only after the run passed. Its last change, the wording of
the message for a feature that another feature implies, was first tested in this run.

The working tree held two things that are not in `6985dfd`. One is an uncommitted edit to `CHANGELOG.md`, which no build, test or script reads. The other is the untracked `tests/fixtures/bd_022/honest/target_override_honest/`, which only BD-022's tests could see. The worker gets no `.git`, so the revision is passed in (`FORL_REVISION`) and checked by the source digest in the record's scope.

What the live run shows:

- **The closure at every milestone is clean.** Closure sizes (crates created up to each milestone) are WK0 6, M0 22, M1 56, M2-PILOT 61, M2-PUBLIC 61, M3 67, M4 70, M5 75 and M6 75. The workspace has 12 members today: the six WK0 crates, four M0 crates (`forl-qty`, `forl-basis`, `forl-stream`, `forl-balance`) and two M1 crates (`forl-thermo-bridge`, `forl-unitops`). No member reaches a crate or a feature scheduled after its own milestone.
- **The WK0 isolated build** (e2e step 3, a fresh target directory) ran `cargo build --locked -p forl-types -p forl-registry -p forl-runtime -p forl-store -p forl-src -p xtask`. It finished in 127 s with exit 0 and compiled 149 packages, among them exactly the six WK0 crates from FORL. The copy of that receipt inside the `GateRunRef` comes from the `lint all` run later in the same job: it reused the built artifacts, so it reports 0 s. It is the same command over the same lockfile, not a second cold build.
- **G-WS-01 at WK0** ran seven lints: L-1, L-2 and L-4 (`lint deps`), L-5 and L-10 (`check-deps`), the L-11 unsafe clause (`lint unsafe`) and the milestone closure. Each exited 0 with no findings. Every row's verdict is `pending`, not `pass`, because no owner bead (BD-021, 023, 024, 025) is closed. The record's `pending_rows` also lists L-3, L-6, L-7, L-8 and L-9, whose commands do not exist yet.

## G-WS-01 again, at `25f1337` (2026-12-03): the predicate digest is registered

BD-086 registered G-WS-01's predicate row in `registries/gates.toml` (digest `f925e612…51a0`, `bebc9b1`). The gate ran
again at `main`'s head so that the record carries that digest.

| Field | Value |
|---|---|
| Source | commit `25f1337924b117e18dae8896336d808dfcbd3c65`, the head of `main`. The tracked tree was clean (the job's script checks `git diff --quiet HEAD`) |
| Host | rch worker `ts1`, `x86_64-unknown-linux-gnu`, `rustc 1.100.0-nightly (908501772 2026-08-30)` |
| Tracker export | `.forl-rch-inputs/issues-head-25f1337.jsonl`, byte-identical to `25f1337`'s `.beads/issues.jsonl`, BLAKE3 `0d73d120…d330` (the record's `tracker_export`) |
| Predicate digest | `f925e61211bc59a77da171afef8e6b3cc58af363fba105e99b1e193d39b951a0`, equal to the registered row. `xtask lint gate-ref` on the record exits 0 (`"predicate_digest":"matches"`). On the 2026-12-01 record it exits 8, as it should for a `null` digest |
| Scope | source digest `db23fca0…87db` over 499 files. Recomputed locally from `git show 25f1337:<path>` over the 498 tracked files under `SOURCE_ROOTS`, the digest is `7d0b63c8…6b15`. Adding the untracked `crates/.DS_Store` (macOS Finder metadata, gitignored, which rch synced) gives exactly `db23fca0…87db`. So the run saw `25f1337` plus that one file. `.rchignore` now excludes `.DS_Store` |
| Rows | L-1, L-2 and L-4 (owner BD-023, in progress), L-5 and L-10 (BD-025, open) and the milestone closure (BD-024, open): exit 0, 0 findings, `pending`. The L-11 unsafe clause: exit 0, 0 findings, `pass` (BD-021 closed). L-3, L-6, L-7 and L-8 are not online (their phases have not started); L-9's command does not exist yet |
| Result | exit 0, verdict `pending` |
| `gate_run_ref-25f1337.json` | the `GateRunRef`. BLAKE3 `137b5b56a81a340f2778bf62c7b9b5a4a3cdac44c9b2b4fcd0f72ba7306f67a4` |
| `lint_all-25f1337.jsonl` | `xtask lint all --gate G-WS-01`'s rows and summary. BLAKE3 `0761c1383fb114c54d437f24845b1336a7b91c8c40d383e27e6605fa6d145105` |

The same job ran `cargo check --workspace --all-targets --locked` (exit 0) and `cargo test -p xtask` (319 passed,
2 failed). Neither failure is BD-024's:

- BD-023's `deps_transcription_complete` failed because the parallel stream's `72db014` gave `forl-emissions` a
  `forl-types` edge that its §60.3 cell does not list. §60.3 erratum E-WK0-01 now covers it.
- BD-031's `live_tree_registration_is_clean` failed on refusal codes raised in the parallel stream's crates without a
  row in `registries/refusals.toml`.

`cargo fmt --all --check` reported 69 files, none of them in `xtask` or `forl-registry`.

## Acceptance criteria

- [x] `registries/milestones.toml` lists WK0, M0, M1, M2-PILOT, M2-PUBLIC and M3–M6, with crate and feature sets. It
      cross-checks against `crates.toml`, and the planted mismatches (`registry_crosscheck_planted`,
      `m2_public_manifest_planted`, `m5_market_regional_missing_planted`) fail.
- [x] The WK0 closure builds alone on actual code: e2e step 3, above, on x86-64. There is no aarch64 run.
- [~] The later-phase edge rules run on fixture manifests: 15 planted cases fail with exactly their expected findings,
      and 6 honest cases pass. The isolated-build receipt of each later milestone is attached at that milestone's
      exit, once its slices exist. That is not BD-024's to produce now.
- [x] Liveness: `forl-matdb → forl-assay` without `assay` fails (`matdb_assay_without_feature_planted`; also as a
      default-feature request, `matdb_assay_default_planted`).
- [x] Liveness: a warrantd → M5 adapter edge without its feature fails, for each of the four adapters.
- [~] G-WS-01:
  - [x] each planted defect fails. That covers the bead's own (above) and BD-023's K→E edge, same-layer cycle, and
    M0→M1 edge without a feature, plus an L-2, L-5, L-10 and L-11 defect and an edge missing from the crate table.
    Each case fails exactly its rows;
  - [x] an unreadable `crates.toml` reports errors and exit 5, not a pass;
  - [x] the honest current graph passes;
  - [x] the run is recorded as a `GateRunRef`;
  - [x] the predicate digest is hashed from `registries/gates.toml`: the `25f1337` record carries the registered
    digest, and `lint gate-ref` accepts it. The 2026-12-01 record, made before the row existed, says `null`.
- [x] The roster lists every §60.5 lint L-1…L-11 and every named `xtask` lint, each with one owner bead, command,
      phase, gates fed and exit mapping. `lint_roster_one_owner` fails on a duplicate owner and on a missing §60.5 id.
      `lint_roster_owner_closed_without_command` fails on an owner closed while its command is absent.
- [x] `xtask lint all --gate G-WS-01` runs, at WK0, L-1 (with `edge_not_in_crate_table`), L-2, L-4, L-5, L-10, the L-11
      unsafe clause and the milestone closure. The `GateRunRef` configuration names those ids. A later lint joins
      when its command is in `cli::IMPLEMENTED` and its phase has started.
- [x] The aggregate exit follows rule 4 (`lint_all_exit_aggregation`). An input error is never a pass
      (`gate_unreadable_crates_toml`), and an exit outside §69.7's set counts as 2.
- [x] Closing evidence: this directory, `cargo test -p xtask --test bd_024`, the output digest above, and the G-WS-01
      `GateRunRef`.

## Closed on independent verification, and G-WS-01's first pass (2026-12-03)

- **The verifier.** It did not write the code. It checked BD-024's criteria four times, from fresh clones on the dsr
  host `mmax`, and each finding was fixed before the close:
  - a WK0 pass was unreachable, because rows not yet online held the verdict (`cc40044`);
  - a lint whose owner closed before its phase was never run, though the gate could pass (`0bd2afb`);
  - a shared command's findings for another gate were credited to the selected row (`e203fff`);
  - a test read a bead's status from the live tracker (`e203fff`).

  At `e203fff` every criterion is met, and BD-024 closed in `1054eef`. The record is `test_bd_024.txt` (45/45), and
  the verifier's GateRunRef is `gate_run_ref-e203fff.json`.
- **G-WS-01 at WK0 reads `pass`.** The run was `lint all --gate G-WS-01` at `main` `2e5d49c`, from a fresh clone on
  `mmax`, with the committed tracker export. Every owner of a WK0 row is closed (BD-021, BD-023, BD-024 and BD-025).
  - The seven online rows pass: L-1, L-2, L-4, L-5, L-10, the L-11 unsafe clause and the milestone closure.
  - L-3, L-6, L-7, L-8 and L-9 are not due, because their phases have not started and their owners are open.
  - The predicate digest is the registered `f925e612…51a0`, and `lint gate-ref` reports "matches".
  - Files: `gate_run_ref-2e5d49c.json` and `lint_all-2e5d49c.jsonl`.

  This is a WK0 record. Each later lint joins when its owner closes or its phase starts.

## Not verified, or open

- **The G-WS-01 predicate digest was `null` until 2026-12-03.** The 2026-12-01 record predates the registered row.
  The `25f1337` record carries it (above). `xtask lint gate-ref` is also tested against a test-local `gates.toml`
  (stale digest → 8, current → 0, absent → 5).
- **"Every merge" has no trigger.** The repository's GitHub workflows are disabled, and FORL builds only on rch and
  dsr (owner policy, 2026-12-01). So `lint all --gate G-WS-01` runs when someone runs it on a worker. Nothing yet
  blocks a merge on it.
- **The registry correction changes BD-023's data.** `forl-types/verify-core` now says WK0, not M1 (see above). No
  committed BD-023 evidence pins the old `crates.toml` digest, so none of it goes stale. The correction is mine, and
  so was the mistake.
- **The roster is my transcription of the bead's table**, 27 rows. The tests check its structure: one owner per id,
  every §60.5 id present, and the exceptions on the right owners. They cannot check that each cell matches the bead's
  wording, and no one else has compared them.
- **Verified on aarch64.** The independent checks and the G-WS-01 pass ran on `mmax` (aarch64). The earlier results
  above are from x86-64 rch workers.
