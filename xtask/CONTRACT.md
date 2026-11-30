# `xtask` contract (stub)

Layer T (verification and tools), codename Crosscheck. Created at WK0 by BD-021 (§60.4). Dev-only; never shipped.

## Charter

Workspace lints and tools: the §60.5 lints (G-WS-01 from Commit 1), `archive` (WK0), the matdb-pack driver and `loc`
(plan §60.3). At WK0 it carries:

- `xtask lint unsafe`: the L-11 unsafe clause (P1 ruling S1 G02-6). It covers every `forl-*` crate and `xtask`, in the
  main workspace and in each island workspace that exists. BD-024's roster runs it in every G-WS-01 merge run.
- `xtask check one-asupersync`: INV-RT-01/L-10. Exactly one `asupersync` package id (registry `=0.7.0`) in the main
  closure, and only `forl-runtime` names it (L-4).
- `xtask target-dir`: `CARGO_TARGET_DIR` derived from `$BUILD_SSD`, never hardcoded (§60.7). It must agree with
  `scripts/env/forl_cargo_env.sh`.
- `xtask digest`: BLAKE3 of a file (64 lowercase hex, §62.1).
- `xtask receipt validate`: the WK0 `forl.receipt.v1` JSONL fields (§62.6, §72.3 `receipt` profile).

## API

The `xtask` library (`unsafe_lint`, `one_id`, `target_dir`, `digest`, `receipt`) and the `xtask` binary. Exits follow
§69.7: 0 clean, 2 refused or unparseable input, 5 unreadable input, 8 a finding. No `FORL-REF` code is emitted at WK0.

## Invariants

- `#![forbid(unsafe_code)]` at both crate roots (L-11).
- No network or filesystem writes, except the files a subcommand is asked to write.
- Dependencies: `blake3` (pure Rust, no C or assembly) and `serde_json`, at exact pins in the workspace.

## Budget

Capped (§60.3 "cap"). The lint, the check and the tests declare cores 1, memory 512 MiB and wall 10 min in the BD-021
e2e job budget (§72.2 rule 8).
