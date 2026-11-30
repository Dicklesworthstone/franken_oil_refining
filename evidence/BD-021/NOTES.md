# BD-021: Commit 1 week-1 receipts

Bead `forl-ws-u4g`. BD-021 closes with one `forl.receipt.v1` week-1 receipt per declared native host. Each comes
from `scripts/e2e/bd_021_week1_receipt.sh`: build, metadata, lockfile, tests and lints, then the receipt.

## x86-64 Linux: done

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

## aarch64: pending, needs the operator

The only native aarch64 rch worker (`mminiold`) refuses admission. On 2026-11-30 at 10:16 UTC it reported 22 GiB free
against a 30 GiB build-headroom floor, with nothing reclaimable in the rch cache (`disk_headroom_insufficient`). The
dispatcher's local cargo is fail-closed by policy.

BD-021 stays open until one of two things happens:

- about 8 GiB is freed on that worker, then the same script runs there;
- the owner names another native aarch64 host.

Lowering the disk floor is not an option.
