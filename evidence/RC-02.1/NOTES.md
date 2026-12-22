# RC-02.1: registries, contracts and refusal sites

Host: the dsr build host, native aarch64 macOS, on a clean clone, with `CARGO_PROFILE_DEV_OPT_LEVEL=1`. x86-64 was not
run.

`lints.jsonl` holds one row for each of the 13 checks of `scripts/e2e/rc_02_workspace_lints.sh --part registries`.
`test_bd_027.txt` is the `cargo test` output of the contract tests.

In the `cargo test` output, the host's scratch folder is written as `$WORK`. Nothing else in it was changed.

## The 25 unregistered refusal sites

| Sites | What was done |
|---|---|
| 6: `d86.rs`, `vacuum.rs`, `revision.rs` (2) in forl-assay; `coker/parcel.rs`, `hydrotreater/catalyst.rs` in forl-unitops | They relay a `forl-types` time refusal. Each table now names that raiser and its subcase. Nothing registered |
| 1: `fcc/network.rs` in forl-unitops | 109 (clock finer than physics) was the wrong code for a missing or empty interval. Now 902, as in the absorber kernel |
| 1: `certificate.rs` in forl-plan, 933 | Its registered subcase `execution_projection_missing` was not stated. Now it is |
| 4: `d86.rs:38`, `simdist.rs:35`, `vacuum.rs:63` (105) and `revision.rs:259` (212 `assay_missing`) in forl-assay | The crate detects the condition. Registered under erratum E-WK0-03 |
| 2: `certificate.rs:121` (211) and `certificate.rs:123` (716) in forl-plan | The same. 716 is also raised at `terminal.rs:263`, `:301` and `:356` |
| 11 in forl-world: 510 `observation`, 702, 703, 704, 710, 944 | Not registered. The plan gives these codes to the gym, the arena and the clock, so the owner rules (RC-08) |

The added raisers also wait for ratification with the rest of E-WK0-03.

## What the missing contracts had hidden

`check-scope` stopped at the two missing contracts. With them in place it reported 14 modules that no charter covered:
12 in forl-flowsheet and forl-claim, and 2 in forl-unitops. They are now mapped, and `slate` may not be imported by the
flowsheet core.
