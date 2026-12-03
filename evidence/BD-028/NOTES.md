# BD-028: the FrankenSim leaf-closure receipt

Bead `forl-fsleaf-eud`. The tooling is built and tested (commit
[`59b25cb`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/59b25cbb55a43480e4b9fe5a7ab6693570916e90)),
and each of the three candidates (B, C and P) has receipts on both ISAs: x86-64 from rch workers and native aarch64
from the dsr build host `mmax`. Each candidate also has a closure. C's closure passes. B's and P's closures are
well-formed Fail closures, and each names its failing arm. BD-021 (`forl-ws-u4g`), which blocked it, closed on 2026-12-03. An independent verifier checked every acceptance
line on 2026-12-03 (see "Independent verification" below), and the bead closes on that check.

## What a receipt is

`scripts/e2e/bd_028_fsleaf.sh` runs `cargo +nightly-2026-08-31 test -p <crate> --locked` for each of the 13
FrankenSim crates FORL imports. It runs them in a FrankenSim checkout whose seven constellation siblings sit at
their `constellation.lock` pins, and every source tree is clean and read-only. The tree is checked before the runs and
again after them. Each run gives one `forl.fsleaf.run.v1` row, whose counts come from libtest's own summary lines.

The per-host manifest groups the rows into five arms, and its verdict is a pure function of the rows:

| Arm | Crates |
|---|---|
| `core_hash_leaf` | `fs-blake3`, with its vector tests |
| `direct` | `fs-blake3`, `fs-math`, `fs-ivl` |
| `transitive_core` | `fs-qty`, `fs-evidence`, `fs-matdb`, `fs-thermochem` |
| `runtime_pin` | `fs-eproc` |
| `dev_pins` | `fs-casebook`, `fs-detaudit`, `fs-mms`, `fs-vvreg`, `fs-voi` |

The `forl.receipt.v1` record binds the manifest by digest and carries the declared job budget.
`xtask receipt verify-fsleaf` checks the manifest and the receipt; `fsleaf-combine` joins one manifest per ISA into
the closure.

## The x86-64 receipts (rch workers, 2026-12-01)

Each run below was made on an rch x86-64 worker (`x86_64-unknown-linux-gnu`, native) with these settings:

- FORL source commit [`01b7305`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/01b7305b70d8f4ff66a4f819f7f3cfe8d90e1a84);
- toolchain rustc 1.100.0-nightly (908501772 2026-08-30);
- budget: 2 cores, 8 GiB memory, 300 minutes, 19 GiB scratch;
- `verified_by`: `LocalSelfVerified`.

The files are under `rch-x86_64/<candidate>-<revision>/`, outside the directory that `bd_028_fsleaf.sh combine`
reads, so they cannot pair with a CI manifest by accident.

All three receipts were checked again later on 2026-12-01, at FORL
[`69f8f7a`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/69f8f7aba2fde9bf6cccf6e33443e81123bfd815),
after the gas-plant and hydrotreater merges, as an rch job on worker `hz3`. For each one, `verify-fsleaf` exits 0 with
no problems, and `receipt validate` exits 0. The arm verdicts are unchanged.

### B: FrankenSim HEAD at execution, `fe92bd766a`

Resolved with `git ls-remote` at 2026-12-01T03:45:40Z. Run on rch worker vmi1293453.

- **Verdict: fail.** `core_hash_leaf`, `direct`, `transitive_core` and `runtime_pin` pass; `dev_pins` fails.
- 12 of the 13 crates pass: 2,039 tests pass and 1 fails. `fs-thermochem` passes all 914 of its tests, and
  `fs-blake3` passes 77, including 2 vector tests.
- `fs-vvreg` fails `committed_ledger_has_no_orphan_instrument_data_files`, which reports
  `orphan instrument file: data/instruments/percussion-reference-ranges.json`. The prescribed command has no
  `--no-fail-fast`, so cargo stopped at that test binary: 12 binaries ran, with 102 passes. At C, all 22 of
  `fs-vvreg`'s binaries run, with 189 passes.
- The cause is upstream:
  - FrankenSim [`11efdc795`](https://github.com/Dicklesworthstone/frankensim/commit/11efdc795)
    (2026-12-01T00:20Z, "Measure percussion attack, spectra and octave decay against recorded hits") committed that
    file;
  - no row of `data/instruments/ledger.tsv` lists it, so FrankenSim's own test fails;
  - it still fails at FrankenSim HEAD `74b4e502e` (checked 2026-12-01T04:30Z): none of the 42 later commits touch
    the ledger or `fs-vvreg`.
- `xtask receipt verify-fsleaf` accepts the manifest and the receipt (exit 0): a well-formed Fail.

### C: `3a08c11013`, an explicitly chosen revision

This is the last FrankenSim commit before `11efdc795`. It contains the `fs-thermochem` fix `3e579e7e03` that P lacks.
It was chosen after the B and P results, for the reason recorded in its manifest. Run on rch worker vmi1293453.

- **Verdict: pass.** All five arms pass.
- All 13 crates pass: 2,118 tests, 0 failed. `fs-blake3` passes 77, including 2 vector tests; `fs-thermochem` passes
  906 and `fs-vvreg` 189.
- `xtask receipt verify-fsleaf` accepts the manifest and the receipt (exit 0).
- This is one ISA only. C closes only if the native aarch64 run at the same revision, constellation and `Cargo.lock`
  also passes.

### P: `9864034548`, the revision `forl-types` and `forl-qty` pin

Run on rch worker vmi1152480, from FORL `01b7305` like B and C.

- **Verdict: fail.** `core_hash_leaf`, `direct`, `runtime_pin` and `dev_pins` pass; `transitive_core` fails.
- 12 of the 13 crates pass: 2,063 tests pass and 1 fails. `fs-vvreg` passes 187 tests in 21 binaries, since P
  predates the orphan instrument file that fails it at B.
- `fs-thermochem` fails
  `solution::multicomponent::discovery::tests::g3_search_is_deterministic_and_budget_exhaustion_is_explicit`
  (`NoAdmissibleCandidate { attempted_candidates: 1 }`, panicking at `discovery/tests.rs:262`). FrankenSim fixed
  that test in `3e579e7e03` ("align discovery 1-trial budget test with spinodal stability check"), which P predates.
  Cargo stopped at the failure, so 880 tests passed in the first of the crate's 6 test binaries and the other 5 did
  not run.
- `xtask receipt verify-fsleaf` accepts the manifest and the receipt (exit 0): a well-formed Fail.
- An earlier run on rch worker ovh-b, from FORL `59b25cb`, failed the same test in the same way. It wrote no
  manifest, because a scratch cleaner on the worker removed the xtask binary before the 13th row. The script now
  runs a private copy of xtask. That run's partial rows are not committed.

## aarch64 receipts on `mmax`, through dsr (2026-12-03)

Per owner direction (2026-12-03, recorded in `evidence/BD-021/NOTES.md`), native aarch64 work runs on the dsr build
host `mmax` (Apple M4 Pro, `aarch64-apple-darwin`). That avoids `mminiold`'s detached build volume. All three
candidates ran there with the same script, and the files are under `dsr-aarch64/<candidate>-<revision>/`, mirroring
the x86-64 layout. Every run used these settings:

| Field | Value |
|---|---|
| Host | dsr build host `mmax`, `aarch64-apple-darwin`, scope `native` |
| FORL tree | the tracked tree of [`24f05b9`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/24f05b9752e7ede81d9ec12e31d9a970038b92cd), sent with `git archive` (so no `.git`; the commit was passed as `FORL_SOURCE_COMMIT`). The x86-64 runs used `01b7305`. Between the two commits, `bd_028_fetch.sh` and `xtask/src/fsleaf.rs` did not change, and `bd_028_fsleaf.sh` changed only in step 3: since `a43fe50` it records `rustc -Vv` from stdout alone and checks that the output begins with `rustc ` |
| FrankenSim | each candidate's revision, fetched read-only by `scripts/e2e/bd_028_fetch.sh` with its seven constellation siblings at their `constellation.lock` pins. The trees were clean and read-only before and after the runs. The candidate records (label, revision, reason, pin prefix) are those of the x86-64 runs |
| Toolchain | rustc 1.100.0-nightly (908501772 2026-08-30), `nightly-2026-08-31` |
| Execution | cargo ran on `mmax` itself, in the environment dsr's native builds use (`RCH_DISABLED=1`, `RCH_CARGO_WRAPPER_BYPASS=1`, `RCH_CARGO_WRAPPER_ORIGIN=rch`; dsr `act_runner.sh`). `mmax`'s `cargo` is the rch shim, and with that pair it runs the real cargo instead of offloading. No `[RCH]` line appears in the run logs or in any crate log |
| Budget | 6 cores, 16 GiB memory, 300 minutes, 40 GiB scratch, with `$BUILD_SSD` on `mmax`'s external build volume |
| `verified_by` | `LocalSelfVerified` |

On `mmax`, `verify-fsleaf` accepted each manifest and receipt (exit 0). Every per-crate count below equals the
x86-64 count: test passes and failures, exit codes, and the number of test binaries run.

| Candidate | Verdict | Arms | Tests | Manifest BLAKE3 | Receipt BLAKE3 |
|---|---|---|---|---|---|
| C `3a08c11013` | **pass** | all five pass | 2,118 passed, 0 failed; `fs-blake3` 77 (2 vector tests), `fs-thermochem` 906, `fs-vvreg` 189 in 22 binaries. The crate runs took 340 s, against 1,978 s on the x86-64 worker | `7c15653e58a3565f011807e865148ad0ae1eec271b56c46787075009cba60e49` | `ac03f92dec065df0616e790d7d86d38078dd3e124cbc4408b97f4ac4a9efa788` |
| B `fe92bd766a` | fail | `dev_pins` fails | 2,039 passed, 1 failed: `fs-vvreg`'s `committed_ledger_has_no_orphan_instrument_data_files` ("orphan instrument file: data/instruments/percussion-reference-ranges.json"), after 12 binaries and 102 passes, as on x86-64 | `251201b75d76704a4d777800e4320eefb657646803596fabd76faa397a1400fe` | `7074034ebdf7980a0f794594afb6c4075172345ac449330bb8842d3f9efaefb7` |
| P `9864034548` | fail | `transitive_core` fails | 2,063 passed, 1 failed: `fs-thermochem`'s `g3_search_is_deterministic_and_budget_exhaustion_is_explicit`, after 880 passes in its first binary, as on x86-64 | `b8579e4c8f7d24a18125451db63c36258cff77a4899a859c68f2f1887c2daeb3` | `4993f0fb7098403feacb9fee5d94c944584a8b5a645e3ccabfacba2e702cc6d1` |

The first launch of C never started cargo. Its driver hung in bash 5.3 while writing a here-document to a pipe on
macOS (`heredoc_write` blocked in `write`). The driver was stopped and relaunched with the job script sent as a file.
Nothing from the hung launch is in the evidence.

## The closures (2026-12-03)

For each candidate, `xtask receipt fsleaf-combine` joined its two manifests by naming them (the rch x86-64 one and
the dsr aarch64 one). `verify-fsleaf` then checked the closure with both manifests and both receipts, and
`receipt validate` checked each receipt. These ran as rch jobs on Linux workers that produced none of the manifests.
The outputs were written in a scratch directory (`.bd028-out/`) and copied unchanged into `closure-<candidate>-<revision>/`, so
the paths inside the reports name that directory.

| Candidate | Closure verdict | Closure BLAKE3 | Checks |
|---|---|---|---|
| C | **pass** | `763cd560a280466df5074d173eed47611eb236628afd3ac7db260a0cc180fa10` | combine 0, `verify-fsleaf` 0 with no problems, `receipt validate` 0 on both receipts. The job ran on `ovh-a` and again on `vmi1153651`, and both runs produced a byte-identical `closure.json` |
| B | fail: `dev_pins` | `4c6421ac125fcd0bdf340c077e6b80c9aa638e6710e99420516ea2af99f9d59b` | combine 0, `verify-fsleaf` 0 with no problems, `receipt validate` 0 on both receipts. Run on `ts1` at `main` `b5e6287`. The checkout then held the parallel session's uncommitted edits to forl-runtime, forl-wire, forl-types' generated catalogue, `registries/refusals.toml` and four xtask lint files (tree diff BLAKE3 `2efc3e1f…0136`); none of them touches xtask's receipt or fsleaf code. `bd_028` passed 10 of 10 in the same job |
| P | fail: `transitive_core` | `1e4432eecc97c5c95267329a893a2a8ad769d2cb7e322a83ec0d78f897c7c6f9` | the same checks, all 0, in the same job |

Each closure binds its candidate's two manifest digests, FrankenSim revision, FrankenSim `Cargo.lock` BLAKE3, the
seven constellation pins and the toolchain channel. B and P are well-formed Fail closures with the failing arm named
(P1 ruling S1 G02-18). Their failures are FrankenSim's own and the same on both ISAs.

The pairing does not depend on the FORL commit. `fsleaf-combine` requires one manifest per ISA with the same
FrankenSim revision, FrankenSim `Cargo.lock` BLAKE3, constellation pins and pinned prefix. `bd028-fsleaf.yml` was never
a route: it targets GitHub-hosted runners, it never completed a run, and the repository's workflows are disabled.

**Independent verification (2026-12-03).** A verifier that did not write the tooling checked every acceptance line
at `main` `1465499` on `mmax`, from a fresh clone:
- `cargo test -p xtask --test bd_028` passed 10 of 10 (`test_bd_028.txt`, with absolute build paths written
  `$BUILD_SSD`);
- `verify-fsleaf` over each closure with both manifests and both receipts reported no problems
  (`independent-verify-1465499/`);
- `receipt validate` exited 0 on all six receipts;
- re-combining each pair gave a byte-identical closure;
- eleven tampered copies of the evidence were each refused with the expected key;
- a re-run of C's aarch64 leaf closure matched the committed manifest on all 13 rows.

One gap remains: B's and C's manifests record no pinned prefix (P's does), so the prefix refusal was never exercised
for them. The verifier's re-run of C with `FSLEAF_PIN_PREFIX=3a08c11013` passed that check.

## What this means for FORL's pin

`forl-types` (`fs-blake3`) and `forl-qty` (`fs-math`) pinned FrankenSim at P until 2026-12-03. P's closure fails
(`transitive_core`, on both ISAs), while C's passes on both. Plan §59.2 admits a FrankenSim revision only on a passing
build-and-test closure on both ISAs, and §59.3 (INT-cc3-14) admits one revision for every `fs` crate. So both pins
moved to C on 2026-12-03, in the commit that changes `crates/forl-types/Cargo.toml`, `crates/forl-qty/Cargo.toml` and
`Cargo.lock`. `fs-blake3` and `fs-math` are byte-identical at P and C (P is an ancestor of C). G-SUB-RESOLVE's
verdict and the stack lock stay with BD-039 and BD-281.
