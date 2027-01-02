//! `xtask` (T, Crosscheck): FORL workspace lints and tools (plan §60.3, §60.5). Dev-only; never shipped.
//!
//! WK0 (BD-021) adds:
//! - the L-11 unsafe-clause lint;
//! - the one-asupersync-id check;
//! - the `$BUILD_SSD` target-dir derivation;
//! - the volume-path scan and the source-tree digest;
//! - the `forl.receipt.v1` writer and validator.
//!
//! BD-023 adds `lint deps`: L-1 (layer direction), L-2 (formats; no IO in S0) and L-4 (confinement) over
//! `registries/crates.toml`.
//!
//! BD-022 adds `lint close-reasons`: the close-reason policy (`registries/close_policy.toml`) over the `br` export, with
//! the evidence resolved at each close commit.
//!
//! BD-025 adds `check-deps`: the L-5 crate and feature bans, the L-10 one-package-id rule and the FE-17 allow-list
//! (`deny.toml`, `registries/deps_allowlist.toml`).
//!
//! BD-024 adds `lint milestone` (per-milestone closure over `registries/milestones.toml`, with the WK0 isolated build),
//! the workspace-lint roster (`lint --list`) and `lint all`, whose `--gate G-WS-01` run writes the G-WS-01
//! `GateRunRef`: see [`milestone`] and [`roster`].
//!
//! BD-031 adds `lint refusals` (INV-OWN-07): codes, subcases and raisers in the crates against
//! `registries/refusals.toml`, never-reissued alias and retired codes, and the generated catalogue's freshness: see
//! [`refusal_lint`].
//!
//! BD-028 adds the FrankenSim leaf-closure receipt (`receipt fsleaf-*`, `receipt verify-fsleaf`): see [`fsleaf`].
//!
//! BD-039 adds the stack lock to `check-deps`: every package that FORL links and did not write, with its source and
//! features, and the count of their unsafe and foreign code: see [`stack_lock`].
//!
//! BD-038 adds `archive verify`: the independent second-machine re-hash of the WK0 archive's durable copies
//! (G-DATA-SNAP-00 arm 00b): see [`archive_verify`].
//!
//! BD-037 adds `lint wip`: the share of active allocation two or more phases ahead of the current phase (the §70.2
//! soft WIP budget), the BET-18 signal and the M0/M1 deadlock kill record: see [`wip`].
//!
//! RC-04 adds `readme-examples`: README's example commands, what they print and the numbers that README takes from
//! it: see [`readme_examples`].
//!
//! RC-13.1 adds `lint commits`: a commit names its bead, or says why it has none: see [`commits`].
//!
//! RC-03.1 adds `prepush`: whether a commit may be pushed, judged in a clone of the gate's own by a program built from
//! `origin/main`: see [`prepush`].
//!
//! The binary's subcommands are in [`cli`].
#![forbid(unsafe_code)]

pub mod archive_verify;
pub mod budget_parity;
pub mod check_caps;
pub mod check_claims;
pub mod check_deps;
pub mod check_libm;
pub mod check_scope;
pub mod cli;
pub mod close_lint;
pub mod commits;
pub mod deps_lint;
pub mod deps_source;
pub mod det_tags;
pub mod docs_lint;
pub mod fix_routes;
pub mod fsleaf;
pub mod gate_lint;
pub mod goal_lint;
pub mod lexer;
pub mod lifts;
pub mod loc;
pub mod milestone;
pub mod one_id;
pub mod prepush;
pub mod readme_examples;
pub mod receipt;
pub mod refusal_lint;
pub mod roster;
pub mod stack_lock;
pub mod target_dir;
pub mod tree;
pub mod unsafe_lint;
pub mod wip;
