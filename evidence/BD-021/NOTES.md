# BD-021: Commit 1 week-1 receipts

Bead `forl-ws-u4g`. BD-021 closes with one `forl.receipt.v1` week-1 receipt per declared native host. Each comes
from `scripts/e2e/bd_021_week1_receipt.sh`: build, metadata, lockfile, tests and lints, then the receipt.

## x86-64 Linux, at `ff38fba` (2026-11-30): done

| Field | Value |
|---|---|
| Host | rch worker `vmi1153651`, `x86_64-unknown-linux-gnu`, scope `native` |
| Toolchain | `nightly-2026-08-31` (rustc 1.100.0-nightly 908501772 2026-08-30) |
| Source | commit `ff38fbadc3b9cafb2f8afefc7694dac38e96f869`, passed as `FORL_SOURCE_COMMIT` (workers get no `.git`) |
| `transcript_or_input_root` | `b04c8c9b9410c6053c6f2800e950e830144e920343ff155d0d1cd4fdf0039ffb` |
| `Cargo.lock` BLAKE3 | `e6548358e8d82c732134c31c16554339ab9da5b2b97e6af30e846aa3f3350f95` (equals the committed file) |
| Receipt file BLAKE3 | `f84dbd7edcde6d8c73fc132607b5e0e875ffec930af9e9436b0f7f6dfb665716` |
| Budget | 2 cores, 4 GB, 60 min declared |
| Result | `pass`. Steps 1–7 exit 0: one asupersync id; `bd_021` 11 passed; lint unsafe exits 0 on the live workspace and 8 on `no_forbid`, naming `forl-noforbid`; volume scan exits 0 |

How the receipt was checked:

- The source digest was recomputed locally from `git show ff38fba:<path>` over the 57 files in `SOURCE_ROOTS`. It
  equals `transcript_or_input_root`.
- `xtask receipt validate` gives 1 record and 0 problems, exit 0. It ran on the same worker, as an rch job against
  the run's target directory.
- The evidence files hold no absolute path, mount path or `$BUILD_SSD` value.

Files:

- `receipt-x86_64-unknown-linux-gnu.jsonl`: the receipt.
- `e2e-x86_64-unknown-linux-gnu.jsonl`: the `e2e` step log for both attempts. It is append-only; see the first
  attempt below.
- `one_asupersync-x86_64-unknown-linux-gnu.json` and `lint_no_forbid-x86_64-unknown-linux-gnu.json`: the two named
  reports.

## The first attempt failed, and why

The first run was at `9feabb5` (Commit 1). It passed steps 1–5 (the build took 821 s) and failed step 6:
`no_hardcoded_volume_paths` found a planted mount path.

- Without `.git`, the volume-path scan walks the checkout.
- An earlier normal-mode rch test run had left a cargo target pool inside the worker's checkout
  (`.rch-target-<worker>-pool-*`).
- That pool's `tmp/` still held the `planted.sh` that the scan's own liveness test writes. `git ls-files` would
  never list it.

The fix is in `ff38fba`. The no-git walk now also skips:

- rch's `.rch-*` work directories;
- any directory with a signed `CACHEDIR.TAG`;
- the root `.gitignore`'s plain directory patterns.

The test plants a case for each rule, plus negative controls: an unsigned tag, an anchored pattern at depth, and a
wildcard pattern. On failure, the e2e script now also keeps the tail of every step log in the evidence directory,
with the checkout path and `$BUILD_SSD` redacted.

## x86-64 Linux again, at `69f8f7a` (2026-12-01): done

The receipt above was taken at lockfile `e6548358…`. Later merges (the `forl-unitops → forl-basis` edge of §60.3
erratum E-M1-01) changed `Cargo.lock`. An aarch64 receipt must pair with an x86-64 receipt that has the same
`Cargo.lock` BLAKE3 and toolchain channel, so the script ran again at the current commit. The files are in
`x86_64-69f8f7a/`, and the 2026-11-30 receipt stays as it was.

| Field | Value |
|---|---|
| Host | rch worker `hz4`, `x86_64-unknown-linux-gnu`, scope `native` |
| Toolchain | `nightly-2026-08-31` (rustc 1.100.0-nightly 908501772 2026-08-30) |
| Source | commit `69f8f7aba2fde9bf6cccf6e33443e81123bfd815`, passed as `FORL_SOURCE_COMMIT` |
| `transcript_or_input_root` | `da1fb67a9c38c50619d6bd00832feefb1deb124a43db1be742e0163433463be3` |
| `Cargo.lock` BLAKE3 | `2636411b898ff0283e12a9f1b1ddd8feca159d4e7673a6b962f8f833cad92c43` (equals the committed file) |
| Receipt file BLAKE3 | `aa808e2ba1e367a468b18ecb0a360edd28eb33cf4f222ead872c1bc2a69bac94` |
| Budget | 2 cores, 8 GB, 120 min declared |
| Result | `pass`. Steps 1–7 exit 0: the build took 463 s; one asupersync id; `bd_021` 11 passed; lint unsafe exits 0 on the live workspace and 8 on `no_forbid`, naming `forl-noforbid`; volume scan exits 0 |

How it was checked:

- The source digest, recomputed locally from `git show 69f8f7a:<path>` over the 206 files in `SOURCE_ROOTS`, equals
  `transcript_or_input_root`.
- `xtask receipt validate` gives 1 record and 0 problems, exit 0. Unlike the first receipt's check, it ran on another
  worker (`vmi1293453`), as an rch job against the committed file.
- The evidence files hold no absolute path, mount path or `$BUILD_SSD` value.
- The run wrote into a scratch output directory (`FORL_BD021_OUT=.bd028-out/bd021-x86`), so step 7 of the step log
  names that path. The four files were copied unchanged into `x86_64-69f8f7a/`; the receipt's BLAKE3 above is the
  committed file's.

## aarch64 macOS, at `a43fe50` (2026-12-03): done

Per owner direction (2026-12-03: not limited by `mminiold` disk space; run on native Apple Silicon `mmax` / Mac Mini M4 Pro via `dsr`), the script ran on `mmax` (`aarch64-apple-darwin`) at commit `a43fe50` — the first commit carrying the stdout-only `rustc -Vv` fix and sharing the exact same `Cargo.lock` BLAKE3 (`2636411b…`) and `nightly-2026-08-31` toolchain channel as `x86_64-69f8f7a/`. The files are in `aarch64-a43fe50/`.

| Field | Value |
|---|---|
| Host | `dsr` native host `mmax` (Apple M4 Pro), `aarch64-apple-darwin`, scope `native` |
| Toolchain | `nightly-2026-08-31` (rustc 1.100.0-nightly 908501772 2026-08-30) |
| Source | commit `a43fe505398977390921cbbc9be9a8cc327b0531` (`git work tree, clean`) |
| `transcript_or_input_root` | `02e187f9677921f013a56f9f425f4e9c18548d412bf7a2d6d076494323bb6505` |
| `Cargo.lock` BLAKE3 | `2636411b898ff0283e12a9f1b1ddd8feca159d4e7673a6b962f8f833cad92c43` (equals `x86_64-69f8f7a/`) |
| Receipt file BLAKE3 | `4a68df6c2972fe8947680f4b25eaad21f2e4b6f57177ed9d134b7185544b0fbf` |
| Budget | 6 cores, 16 GB, 120 min declared |
| Result | `pass`. Steps 1–7 exit 0: the build took 257 s; one asupersync id; `bd_021` 11 passed; lint unsafe exits 0 on the live workspace and 8 on `no_forbid`, naming `forl-noforbid`; volume scan exits 0 |

How the receipt was checked:

- The source digest, recomputed locally from `git show a43fe50:<path>` over the 206 files in `SOURCE_ROOTS`, equals
  `transcript_or_input_root`.
- `stack_lock` (`59b86866…`), `dependency_closure` (`9345da81…`), `toolchain.digest` (`4d9196e9…`),
  `one_asupersync_report` (`69be9b04…`), `lint_unsafe_live` (`fccdc17b…`), and `lint_unsafe_no_forbid`
  (`1bc13cd5…`) match `x86_64-69f8f7a/` byte-for-byte across ISAs.
- The evidence files hold no absolute path, mount path or `$BUILD_SSD` value (the script wrote to relative
  `FORL_BD021_OUT=.bd021-out/aarch64-a43fe50` and the four files were copied unchanged into `aarch64-a43fe50/`).
- Executed through `dsr build` (`darwin/arm64`) on `mmax` with `$BUILD_SSD` pointed at an external build SSD (828 GiB
  free) and `CARGO_BUILD_TARGET` unset so the native `debug/xtask` path matches `bd_021_week1_receipt.sh`.
- Independent `xtask receipt validate` exited 0 on Linux `rch` worker `ovh-a` (`cargo run --locked -p xtask -- receipt validate evidence/BD-021/aarch64-a43fe50/receipt-aarch64-apple-darwin.jsonl`, job `j-30136279324689994`).

### Earlier `mminiold` attempts (preserved for audit trail)

The earlier native aarch64 rch worker was `mminiold`. The dispatcher's local cargo is fail-closed by policy.

- **2026-11-30, 10:16 UTC.** It refused admission: 22 GiB free against a 30 GiB build-headroom floor, with nothing
  reclaimable in the rch cache (`disk_headroom_insufficient`).
- **2026-12-01.** It refused again, at 20 GiB free against 40 GiB of headroom counting active reservations. With the
  owner's approval, two idle project trees were moved off it into verified archives (stream SHA-256, entry count and
  per-file manifest all matched). That raised its free space to 47 GiB.
- **Still blocked on `mminiold`.** The worker's external build volume has not been attached since a reboot on
  2026-11-30, and rch's worker paths live on that volume. So every build there ends "completion unconfirmed" and rch
  puts the worker into temporary bypass. That covers this project's probe on 2026-12-01 and other projects' builds the
  same morning.
- **Routing.** The worker declares `os = "darwin"`, so rch sends it only commands that need darwin: a compilation
  with an `*-apple-*` `--target`, or an invoked command word of `xcrun` or `xcodebuild`
  (`rch-common` `admit_preflight::os_from_command_and_targets`). The script's `bash -c` is opaque to that check, so
  the run invokes the job as `xcrun bash -c …` and unsets the `SDKROOT`, `CPATH` and `LIBRARY_PATH` that `xcrun` adds,
  so the build environment matches a plain shell. The worker's own `cargo` is an rch shim. rch 2.1.37 adds
  `RCH_CARGO_WRAPPER_BYPASS=1` and `RCH_CARGO_WRAPPER_ORIGIN=rch` to a remote command's environment
  (`rch/src/transfer.rs`), and with that pair the shim runs the real cargo instead of offloading again. Additionally,
  `rch-wkr 2.1.37`'s macOS `disk_supervisor/ledger.rs` fails post-command cleanup (`RCH-E330`) on non-Linux workers,
  making `dsr` on `mmax` the clean native `aarch64-apple-darwin` execution path.
- **No GitHub-hosted runners.** FORL builds and tests only on rch workers and dsr build hosts (owner policy,
  2026-12-01). An earlier `week1-receipt.yml` run on GitHub's runners is not evidence, and all of the repository's
  workflows are disabled. That run did expose one real script defect, which applies to any host that installs the
  pinned toolchain on first use: the script captured `rustc -Vv` with `2>&1`, so rustup's "info: syncing channel
  updates …" line led the record and `receipt write` refused it ("`rustc_version` must be `rustc -Vv` verbatim"). The
  validator was right. Since `a43fe50` the script records `rustc -Vv` and `cargo -V` from stdout only, and step 2
  refuses output that does not begin with `rustc ` or `cargo `.

Lowering the disk floor is not an option.
