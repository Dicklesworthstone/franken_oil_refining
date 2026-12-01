# BD-023: the crate registry and `xtask lint deps`

Bead `forl-cratesreg-e50`. The bead is implemented and its evidence is below. It is **not closed**: BD-021
(`forl-ws-u4g`) blocks it and still lacks its aarch64 week-1 receipt. Under §72.2 rule 3 and BD-022's rule 5, this bead
will not be closed while BD-021 is open.

## What was built

- **`registries/crates.toml`** (schema `forl.crates.v1`) has one row per crate of the §60.3 table: 75 rows, with the
  five `forl-dispatch-*` crates counted separately. Each row records:
  - the crate's layer, K tier and codename;
  - its first-slice phase and its M6 kLOC budget (informational; budgets are BD-027's);
  - its FORL dependencies: unconditional `deps`, and `late_deps` behind a named feature with their phase;
  - its declared same-layer edges (K→K and E→E, with tier pairs), its features with their phase, and its upstream
    crates (keyed to 22 `[[upstream]]` rows);
  - its island membership (§60.6) and the OPEN-OWN-09 crate policy.

  The table is hand-transcribed. `tests/fixtures/bd_023/sec_60_3_deps.toml` is generated from the plan's §60.3 text
  by `extract_sec_60_3.py` and bound to that section by its BLAKE3. The test `deps_transcription_complete` finds no
  difference between the two.
- **`xtask lint deps`** (`xtask/src/deps_lint.rs`, `xtask/src/deps_source.rs`) checks three lints:
  - **L-1, layer direction:** no upward-layer or upward-tier edge; no undeclared same-layer edge; no same-layer or
    dev-edge cycle; no edge missing from the crate table; no late edge without its feature; no island crate in the
    main workspace. Dev edges are listed separately and checked under their own rule.
  - **L-2, formats and IO:** formats (`Digest32`, the codec trait) are declared only in S0, and S0 does no IO. IO is
    checked through the dependency closure and through the source, including `std::net`, process, environment and
    path IO, `use` aliases, and source-only mutations.
  - **L-4, confinement:** asupersync and `fs-qty` reach only their owning crates, dev-only edges included.

  The report is a pure function of three inputs, each digested in its header: the registry bytes, the canonical
  `cargo metadata` with repository-relative paths, and a sorted source snapshot. Exits follow §69.7: 0 clean,
  8 a finding, 2 malformed input, 5 unreadable input, 6 an ambiguous name. No `FORL-REF` code is printed.

## The run

| Field | Value |
|---|---|
| Source | commit `b1e5b07280fb6b301cb95dc3cdd833fd9e571e9f` |
| Host | rch worker `ovh-b`, `x86_64-unknown-linux-gnu`, toolchain `nightly-2026-08-31` |
| Budget | 2 cores, 4 GB, 20 min declared |
| Gates in the same job | `cargo fmt --all -- --check` 0; `cargo clippy --workspace --all-targets -- -D warnings` 0; `cargo test -p xtask` 0 |
| `test_output.txt` | `cargo test -p xtask --test bd_023`: 45 passed, 0 failed. BLAKE3 `f7bf4621a4cd1f633d76bb91311a759c62a19d2907418a3b209ebac4404dcece` |
| `gate.jsonl` | `scripts/e2e/bd_023_lint_deps.sh`, steps 0–7, all exit 0. BLAKE3 `c0aaa1fb46b4280f552733cf721442e5b0c0925acdf611c1101bdc5f71ee991a` |
| `live-report.jsonl` | The live workspace: 6 members, 7 FORL edges, 6 upstream edges, 0 dev edges, 0 findings, 5 advisories, exit 0. BLAKE3 `cb17ece7ef0c51695cf318836eafd7ab3e7a1f7ba3102ea23ac41055c137d0dc` |
| Report inputs | registry `f648ddd2…bfb2`, metadata `a7e4b368…6960`, source snapshot `8ffdcd4d…7b4d` (20 files) |

The worker gets no `.git`. The source manifest digested before the job (1,454 files) was unchanged afterwards, and
it equals a `git archive` of `b1e5b07` byte for byte (see `evidence/BD-022/NOTES.md`, which shares the job).

The e2e steps:

- **Step 1, the live workspace:** exit 0.
- **Steps 2 and 4, the fixtures:** 22 planted graphs each exit 8, naming exactly their expected lint, subcase and
  edge or file. 11 honest controls exit 0. Examples:
  - `k_to_e_planted` gives `L-1 layer_upward forl-balance → forl-clock`;
  - `l2_use_alias_planted` gives `L-2 source_io_path` at `crates/forl-types/src/lib.rs`;
  - `dev_only_fs_qty_planted` gives `L-4 confinement forl-stream → fs-qty`.
- **Step 3, the registry:** 75 rows, and every workspace member has one.
- **Step 5, the transcription:** the registry matches the mechanical §60.3 transcription with no difference, and the
  live workspace has no dev edges.
- **Step 6, the exits:** a malformed registry exits 2, and an unreadable one exits 5.

The five advisories are guidance, not findings. Four §62.3 domain tags are declared as code constants in `xtask`
(`close_lint.rs` ×3, `deps_lint.rs` ×1). The fifth is the `forl.receipt.v1` tag in `receipt.rs`, whose home is
`forl-wire` from M0.

## Not verified, or open

- **The close.** BD-023 stays `in_progress` until BD-021 closes.
- **aarch64.** BD-023's acceptance does not require a second ISA, and the report is built to be ISA-independent: its
  inputs are digests of bytes, not of host paths. It has run only on x86-64.
- **Independence.** The author of the lint also wrote the hand transcription and the extractor. The comparison catches
  a hand-copying error. It would not catch a misreading of a §60.3 cell's meaning that both the registry and the
  extractor share. No second party has reviewed the registry.
