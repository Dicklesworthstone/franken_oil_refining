# BD-028: the FrankenSim leaf-closure receipt

Bead `forl-fsleaf-eud`. The tooling is built and tested (commit
[`59b25cb`](https://github.com/Dicklesworthstone/franken_oil_refining/commit/59b25cbb55a43480e4b9fe5a7ab6693570916e90)),
and x86-64 receipts exist for three candidates (B, C and P). The bead is **not closed**:

- A closure needs a native aarch64 manifest and a native x86-64 manifest at the same FrankenSim revision,
  constellation and `Cargo.lock`. No aarch64 manifest exists yet, so no candidate has a closure.
- BD-021 (`forl-ws-u4g`) blocks the bead.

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
  also passes. `.github/workflows/bd028-fsleaf.yml` runs C on `ubuntu-24.04-arm` and `ubuntu-24.04` by default.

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

## aarch64: not run yet

C's aarch64 leaf has two possible hosts:

- **The native aarch64 rch worker `mminiold`.** Its free space is no longer the blocker (it is up from 20 to 47 GiB).
  Its external build volume has not been attached since a reboot, so every rch build there ends "completion
  unconfirmed". The details, and how a job is routed to that `os = "darwin"` worker, are in
  `evidence/BD-021/NOTES.md`.
- **`bd028-fsleaf.yml` on `ubuntu-24.04-arm`.** The Actions queue stalled for most of 2026-12-01 and had drained by
  12:58 UTC. This workflow has not run yet. Before its first run, `bd_028_fsleaf.sh` got the fix that the BD-021
  workflow's first run called for: it records `rustc -Vv` from stdout only, so rustup's install progress cannot lead
  the record that the receipt checks.

The pairing does not depend on the FORL commit. `xtask receipt fsleaf-combine` requires one manifest per ISA with the
same FrankenSim revision, FrankenSim `Cargo.lock` BLAKE3, constellation pins and pinned prefix. The workflow makes its
own x86-64 manifest and combines the pair itself. An aarch64 manifest of C could also be combined with the rch x86-64
manifest above, but only by naming both files deliberately, because the rch files sit outside the directory that
`bd_028_fsleaf.sh combine` reads.

## What this means for FORL's pin

`forl-types` (`fs-blake3`) and `forl-qty` (`fs-math`) both pin FrankenSim at P. P's leaf fails on x86-64
(`transitive_core`), while C's passes. INT-cc3-14 admits one FrankenSim revision for every `fs` crate, so moving the
pins from P to C is the natural next step if C's aarch64 run passes. That is an integration decision for the owner,
not a change made here.
