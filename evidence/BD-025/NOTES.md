# BD-025: `xtask check-deps` (L-5 bans, L-10 one package id, FE-17 allow-list)

Bead `forl-deny-fdz`. The bead is implemented, and its evidence is below. It is **not closed**: BD-023
(`forl-cratesreg-e50`) blocks it. BD-023 in turn waits on BD-021 (`forl-ws-u4g`), which still lacks its aarch64
week-1 receipt. `br` refuses to claim BD-025 while that holds, and this bead will not be closed until it clears
(§72.2 rule 3).

## What was built

- **`xtask check-deps`** (`xtask/src/check_deps.rs`, wired in `xtask/src/cli.rs`). For each closure (the main
  workspace, then each island workspace present on disk), it runs `cargo metadata --filter-platform` once for each
  of the three native targets in `deny.toml`. The production closure is everything reachable over normal and build
  edges from a member outside layer T (`registries/crates.toml`). Dev edges and T members are listed in the
  summary's `dev_non_suite` and never count as production. The checks, each with a stable rule id:
  - crate bans, `L-5/<crate>`, `L-5/c-solver` and `INV-WAR-5/ot-write-client`, matched by package name, so a renamed
    dependency is still caught;
  - feature bans on any resolved package: `L-5/asupersync-sqlite`, `L-5/clarabel-sdp` and
    `FD-08/fnx-runtime-asupersync-integration`;
  - `chrono` and `time`:
    - `L-5/chrono-time-direct`: named directly by a production member;
    - `L-5/chrono-time-transitive`: entering through a direct dependency with no `[[time_foundation]]` row;
    - `L-5/chrono-time-public-api`: a public item that names either, directly, through a `use` alias, through an
      extern rename, or through one level of a foundation's re-export. The finding names the file, the line and the
      resolved path;
  - `L-10/<name>`: two package ids for asupersync, `fnx-classes` or an `fs-*` crate in one closure.
    `L-10/fs-revision`: two FrankenSim revisions among the `fs-*` crates;
  - `FE-17/unadmitted`, `FE-17/pin-mismatch` and `FE-17/empty-reason`, for the allow-list.

  Every finding carries its closure, target, version, source and inverted path (the crate first, then each importer,
  as `cargo tree -i` prints it). Exits follow §69.7: 0 clean, 8 a finding, 2 malformed input, 5 unreadable input,
  6 an allow-list name matching two packages in one production closure. No `FORL-REF` code is printed.
- **`deny.toml`** (repository root; not a cargo-deny configuration). It holds the three targets, the two non-suite
  upstream rows (Clarabel and the FD-21 signer), 14 crate-ban rules (12 L-5 crates, `L-5/c-solver` and `INV-WAR-5/ot-write-client`) and 3 feature-ban rules, each with its `why`,
  and the L-10 patterns. It covers every item of the plan's L-5 row (§60.5): tokio, hyper, reqwest, axum; rusqlite,
  sqlx and asupersync's `sqlite` feature; arrow, parquet, polars; petgraph; `chrono` and `time`; ort, fastembed;
  HiGHS and other C solvers; Clarabel `sdp*`; OT write clients (INV-WAR-5). It also covers FD-08's `fnx-runtime`
  feature (the FD-08 row of the plan's FrankenSuite dependency table).
- **`registries/deps_allowlist.toml`**, the FE-17 allow-list. It has one row, `smallvec =1.16.6`, for `forl-stream`'s
  inline origin vector, with its provenance (`f6ff347`, BD-055). It has no `[[time_foundation]]` row, because no
  `chrono` or `time` resolves anywhere. Clarabel is not admitted while OPEN-OWN-17 is open.
- **Fixtures:** `tests/fixtures/bd_025/`: 41 workspaces written by `make_fixtures.py`, with `cases.json` giving each
  one's exit and exact (rule, crate) findings.

## The run

| Field | Value |
|---|---|
| Source | commit `0264a2df9936ec47765c0fcf438b54a7f748a1c8`, lockfile BLAKE3 `2636411b…2c43` (the BD-021 lockfile) |
| Host | rch worker `ovh-b`, `x86_64-unknown-linux-gnu`, `rustc 1.100.0-nightly (908501772 2026-08-30)` (`nightly-2026-08-31`) |
| Budget | 2 cores, 4 GB, 20 min declared |
| Gates in the same job | `cargo fmt --all --check` 0; `cargo clippy -p xtask --all-targets -- -D warnings` 0; `cargo test -p xtask` 0 (190 tests: 27 unit, and 11, 47, 45, 50 and 10 in `bd_021`, `bd_022`, `bd_023`, `bd_025` and `bd_028`); `xtask lint deps` 0; `xtask lint unsafe` 0 |
| `test_output.txt` | `cargo test -p xtask --test bd_025`: 50 passed, 0 failed. BLAKE3 `6af3759aea6b08a8e600fb77d66d7106522f9f64e79dc575dc3c77653a8fec2c` |
| `gate.jsonl` | `scripts/e2e/bd_025_check_deps.sh`, steps 0–6, 46 lines, every one exit 0. BLAKE3 `0a70c780fe4c4c7495cc53b816809361c55ef953f46f83731ba06456b807604b` |
| `live_report.jsonl` | The live workspace: one summary line, 0 findings, exit 0. BLAKE3 `18519958a4646dbfba03812edc2abf427c902720651341070b1e531ebc38a226` |

The working tree held two things that are not in `0264a2d`. One is an uncommitted edit to `CHANGELOG.md`, which no build, test or script reads. The other is the untracked `tests/fixtures/bd_022/honest/target_override_honest/`, which only BD-022's tests could see. The worker gets no `.git`.

The live report:

- **The main closure**, at the three targets:
  - 11 production members;
  - 151, 150 and 156 production packages, out of 165, 164 and 170 resolved;
  - no `chrono` or `time` resolved;
  - one FrankenSim revision across `fs-blake3` and `fs-math`;
  - the one allow-list row, `smallvec`, used.
- **No island workspace** is present yet. The island path is exercised only by the `island_separate_closure_honest`
  fixture.
- **`dev_non_suite`** lists `xtask`'s five non-suite crates: `blake3`, `proc-macro2`, `serde_json`, `syn` and
  `toml`. `xtask` is layer T, so they are reported but never production.
- **The same bytes in every run.** The e2e printed the same live-report digest in all four gate runs of
  2026-12-01: two before commit, then one each at `3734de3` and `0264a2d`.

Why the closure is resolved per target: unfiltered, `cargo metadata` shows 206 packages, including tokio. Tokio comes
in through `wasm-bindgen-futures`' `cfg(all(target_os = "emscripten", wasm_bindgen_unstable_tokio))` edge, which no
FORL target builds. With `--filter-platform`, none of the three targets resolves tokio.

## Acceptance criteria

- **Bans per §60.5 L-5, including asupersync's `sqlite` feature, C solvers, Clarabel `sdp*` and OT write clients
  (INV-WAR-5).** `deny.toml`. Each of these planted cases fails with exactly its rule id and crate:
  - the twelve crate bans: `tokio_planted` to `fastembed_planted`;
  - the C solver: `highs_planted` (`L-5/c-solver`);
  - the OT write clients: `opcua_planted` and `tokio_modbus_planted` (`INV-WAR-5/ot-write-client`);
  - the features: `asupersync_sqlite_feature_planted`, `clarabel_sdp_planted` and
    `fnx_runtime_asupersync_integration_planted`;
  - `chrono` and `time`: `chrono_direct_planted`, `chrono_transitive_unlisted_planted` and
    `chrono_public_signature_via_foundation_planted`.

  `chrono_public_signature_via_foundation_planted` gives the finding `src/lib.rs:3`, "a public item names
  fs_evidence::Timestamp, which resolves to chrono::DateTime through fs-evidence 0.1.0". The test
  `public_api_finding_names_file_line_and_resolved_path` checks that string exactly.
  `chrono_transitive_allowlisted_honest` and `chrono_private_use_same_graph_honest`, the same graph with the type
  used privately, both pass.
- **One package id per asupersync, `fnx-classes` and `fs-*` crate (L-10), checked per closure.** These fail:
  - `two_asupersync_ids_planted` (0.7.0 and 0.6.2);
  - `two_fnx_classes_ids_planted`;
  - `two_fs_qty_revs_planted` (`L-10/fs-qty` and `L-10/fs-revision`);
  - `fs_mixed_revs_planted`.

  `island_separate_closure_honest` passes: the same two asupersync versions, split between the main workspace and
  `workers/search-worker`. So does `fs_one_rev_honest`.
- **Liveness: each banned crate in a fixture manifest fails with its rule id.** These are the fifteen crate cases
  above. Three more check the matching itself:
  - `banned_deep_planted`: tokio four importers deep. Its inverted path is checked exactly, `tokio 0.1.0 → mid-b →
    mid-a → fs-math → forl-src 0.0.0`;
  - `renamed_tokio_planted`: `rt = { package = "tokio" }`;
  - `property_one_banned_crate_one_finding`: 400 random graphs, each given one literal name from the live ban list
    below a random production package. Every graph yields exactly one ban finding, naming that crate, along a path
    whose every step is a real import. The depths reached are 1 (187 rounds), 2 (141), 3 (66) and 4 (6). The
    honest graph alone yields none.
- **A production manifest naming an unadmitted non-suite crate fails (FE-17).** `unadmitted_non_suite_planted`
  (`nalgebra`) and `clarabel_unadmitted_planted` fail. So do `pin_mismatch_planted` and `empty_reason_planted`.
- **Tested with an OPEN-OWN-17 allow-listed-pin fixture (passes) and a different unadmitted crate (fails).**
  `open_own_17_allowlisted_pin_honest` passes. `unadmitted_non_suite_planted` fails.
  `scratch_clarabel_honest` also passes: Clarabel as a `forl-src` dev dependency and an `xtask` dependency is
  reported in `dev_non_suite`, with no production finding.
- **The honest current workspace passes with zero findings.** The test `honest_workspace` and e2e step 2 both pass,
  and `live_report.jsonl` holds the result.
- **Exits follow §69.7, with no `FORL-REF` code (`exit_codes`).** The test checks each exit:
  - 8: a planted banned crate;
  - 2: a `deny.toml` without a ban's `why`, and an allow-list row without `reason`;
  - 5: a `Cargo.lock` that is a directory, a missing allow-list, or no manifest;
  - 6: `nalgebra` 0.32.0 and 0.33.0 under one allow-list row.

  No output of any case carries `FORL-REF`. E2e step 5 repeats the 2 and 5 cases against the built binary.
- **Closing evidence (§72.2 rule 3).** This directory holds `test_output.txt` from `cargo test -p xtask --test
  bd_025`, with the digests above. The close asserts neither INT-AS-001 nor G-SUB-RESOLVE (BD-281). This check is
  only the one-id input to those gates.

## Not verified, or open

- **The close.** BD-025 stays open until BD-023 closes, and BD-023 waits on BD-021's aarch64 receipt.
- **aarch64.** The binary has run only on x86-64. It resolves the `aarch64-unknown-linux-gnu` and
  `aarch64-apple-darwin` graphs from there with `--filter-platform`, so the live report covers those graphs. It has
  not run on an aarch64 host. The bead's acceptance does not ask for a second ISA.
- **Independence.** One author transcribed the ban list, wrote the fixtures, declared the expected findings and wrote
  the check. Three things limit the damage:
  - the expected findings in `cases.json` were generated before the check was first compiled, and have not changed
    since;
  - `deny.toml` was compared against the plan's L-5 row (§60.5) and the FD-08 row of the FrankenSuite dependency
    table;
  - the property test draws its banned names from the live `deny.toml`, not from a copy.

  A ban the plan adds later must still be added to `deny.toml` by hand. No second party has reviewed the ban list.
- **Limits of the public-API pass.** It is syntactic, over each production member's `src/`. These go unseen:
  - items a macro generates;
  - files pulled in with `include!`;
  - modules whose `#[path]` points outside `src/`;
  - code `build.rs` writes.

  A foundation's re-exports are followed one level only. In the other direction, the pass errs toward reporting: a
  `pub` item inside a private module counts, and so does any `cfg` that contains `not`.
- **FE-17's scope.** It covers the non-suite crates that a production manifest names directly. The dependencies of an
  admitted crate need no rows of their own. Crate bans and feature bans do reach every depth.
- **Fixtures in place.** Run directly on a fixture directory, `cargo metadata` writes a `Cargo.lock` there, since a
  fixture has none. The tests and the e2e script always copy a fixture first.
