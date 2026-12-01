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

The checks were the same as for the first receipt. The source digest, recomputed locally from `git show 69f8f7a:<path>`
over the 206 files in `SOURCE_ROOTS`, equals `transcript_or_input_root`. `xtask receipt validate` ran as an rch job,
and the evidence files hold no absolute path, mount path or `$BUILD_SSD` value.

## aarch64: pending, needs the operator

The only native aarch64 rch worker is `mminiold`. The dispatcher's local cargo is fail-closed by policy.

- **2026-11-30, 10:16 UTC.** It refused admission: 22 GiB free against a 30 GiB build-headroom floor, with nothing
  reclaimable in the rch cache (`disk_headroom_insufficient`).
- **2026-12-01.** It refused again, at 20 GiB free against 40 GiB of headroom counting active reservations. With the
  owner's approval, two idle project trees were moved off it into verified archives (stream SHA-256, entry count and
  per-file manifest all matched). That raised its free space to 47 GiB.
- **Still blocked.** The worker's external build volume has not been attached since a reboot on 2026-11-30, and rch's
  worker paths live on that volume. So every build there ends "completion unconfirmed" and rch puts the worker into
  temporary bypass. That covers this project's probe on 2026-12-01 and other projects' builds the same morning.
- **Routing.** The worker declares `os = "darwin"`. rch admits a `--job` there only when the invoked command is a
  native Apple tool (`rch-common` `admit_preflight::os_from_command_and_targets`). The run therefore invokes the job as
  `xcrun bash -c …` and unsets the `SDKROOT`, `CPATH` and `LIBRARY_PATH` that `xcrun` adds, so the build environment
  matches a plain shell.
- **The other route.** `week1-receipt.yml` runs the same script on GitHub's native Arm runner. The Actions queue has not
  started a run since 01:39 UTC on 2026-12-01.

BD-021 stays open until one of these happens:

- the external volume is reattached, then the script runs on `mminiold` at a commit whose `Cargo.lock` BLAKE3 is
  `2636411b…` (or both ISAs run again);
- `week1-receipt.yml` completes on `ubuntu-24.04-arm` under the same condition;
- the owner names another native aarch64 host.

Lowering the disk floor is not an option.
