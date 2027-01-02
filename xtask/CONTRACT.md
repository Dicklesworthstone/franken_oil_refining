# `xtask` contract

Layer T (verification and tools), codename Crosscheck. Created at WK0 by BD-021 (§60.4). Dev-only; never shipped.

## Charter

Workspace lints, registry checks, archive verification, and receipt tooling for FORL (plan §60.3, §60.5):

- `xtask lint unsafe`: L-11 (`#![forbid(unsafe_code)]`, no `allow(unsafe_code)`, no `unsafe` in main workspace and islands; BD-021).
- `xtask lint deps` and `xtask lint deps-transcription`: L-1 layer direction / declared same-layer edges / feature-gated late edges / §60.3 table parity, L-2 durable formats & S0 no-IO, L-4 sole-importer confinement, of a dependency (BD-023) and of a path in the source (BD-043.1).
- `xtask check-deps`: L-5 crate/feature bans and `chrono`/`time` isolation, L-10 one package id per closure, FE-17 allow-list (`deny.toml`, `registries/deps_allowlist.toml`; BD-025).
- `xtask check-deps --write-lock FILE | --lock FILE | --inventory | --int-as-001`: L-11 admission (BD-039). The stack lock (§60.7) names every package that FORL links and did not write, by §59.6's admission identity, and every way to `fs-qty`; a tree that differs from an admitted lock is refused 901, which `forl-runtime` raises and this command relays. A `franken-stack.lock` at the root is always compared. The lock says what the manifests declare: a toolchain or a profile that the environment sets for a build stands in that build's receipt alone. The inventory counts the `unsafe` and foreign code in the Rust files of each `[[upstream]]` row's packages, without their tests, examples and benches; code that a build script writes, and C, are not read. The record of INT-AS-001 reads PASS only over a `Cargo.lock` with the pin, the output of `cargo deny` and one package id at every target; that git tracks the file, `scripts/e2e/bd_039_resolve_candidate.sh` asks.
- `xtask lint close-reasons`: typed bead close reasons, evidence triple resolution at close commit, close-time receipts, open-blocker refusal (BD-022).
- `xtask lint milestone`: per-milestone closure against `registries/milestones.toml` and `registries/crates.toml`, optional `--build` isolated WK0 build (BD-024).
- `xtask lint refusals`: INV-OWN-07 code, subcase, raiser, alias/tombstone, and generated-catalogue freshness verification (BD-031).
- `xtask lint fix-routes [--root DIR] [--refusals FILE] [--verbs FILE]`: every refusal remedy resolves, for the earliest phase it is raised in, to its §60.9 route class (verb, registered human act, typed retry or host remedy) against a phase-tagged verb table. `registries/verbs.toml` arrives with BD-196; until then pass `--verbs` (BD-031).
- `xtask lint registries`: `forl-registry` typed load check via `forl-store` plus compiled Day-1 owner-ruling lint (BD-032).
- `xtask lint --list`, `xtask lint all [--gate G-WS-01]`, `xtask lint gate-ref`: unified lint roster and `GateRunRef` writer/verifier (BD-024).
- `xtask lint gates`: L-GATE registry check over `registries/gates.toml` and `.beads/issues.jsonl` (BD-086). The rules are `forl_registry::lgate`.
- `xtask check-forl-claims` (feature `vv`, M0): L-GATE, L-PRED and the claim rows of `forl-claims.json` against the registers; `--import FILE=BLAKE3` takes recorded gate runs to the end of `registries/gate_runs.toml` byte for byte (BD-086).
- `xtask select-closure` (feature `vv`, M0): G-SUB-RESOLVE and KILL-FLG-01 (BD-281), decided by `forl-vv` over the committed `franken-stack.lock`, `evidence/BD-040/disposition.jsonl` and what each host's folder below `evidence/BD-281/` holds. It writes `selected_closure.json`, `kill_flg_01.jsonl` and each host's `run_*.json`. Exit 0 for Pass, 6 for Pending, 8 for Fail.
- `xtask beads import --tracker DIR` (feature `vv`, M0): the packages and beads of the plan's §72.7 as issues of the tracker in DIR, written by `br` (BD-036.1). `forl-vv` reads the plan and says what is missing. `br` gets none of the variables that would send it to another tracker, and a `.beads/redirect` is refused. Nothing is written while the plan's tables have a fault, a second import changes nothing, and one that broke off goes on. Exit 0 when the tracker, read again, has every issue and edge; 2 for a plan that does not read; 5 when `br` fails; 6 when two issues have one reference; 8 for a finding. `--journal FILE` gets a line for each write, and `--dry-run` writes nothing.
- `xtask lint docs`: README's status block between its markers says what the tracker, `registries/goals.toml` and the gate runs on record say, and every repository path exists that README, CHANGELOG and AGENTS.md name in a link or alone between backticks (a command line is not read); `--write` makes the block again (RC-15). A stale block is for the nightly run to report, not for the push gate.
- `xtask lint lifts` (L-7): the head of a file that was lifted from a sister repository names it as its row in `registries/lifts.toml` does, and no other file says so (BD-176.1).
- `xtask lint goals`: every goal, scenario, bet and anti-goal of the plan's Part I has a row in `registries/goals.toml` whose beads and gates exist and whose state is earned; `--table` prints the status table (RC-14).
- `xtask lint wip`: rolling 7-day active allocation share two+ phases ahead, BET-18 signal, and M0/M1 deadlock check (BD-037).
- `xtask lint wip --stall [--issues FILE] [--at T] [--record FILE]`: the BET-18 kill line alone, from the tracker's export and without an allocation log: the last close in the open M0/M1 blocker closure, the days since, and when the line falls. It warns and exits 0. A bead that did not exist yet at `T` is left out, here and in `lint wip` (RC-16).
- `xtask lint commits RANGE`: each commit names its bead or says `no-bead: REASON`; lines changed by phase are a diagnostic (RC-13.1).
- `xtask prepush COMMIT`: whether a commit may be pushed. It runs in a clone of its own on a build host, built from `origin/main`: the rules of its list (`xtask/push_gate.toml`), format, clippy over every target, the lints, and the tests of the changed crates and all that depend on them. What is red stands in the list with its count, which may only fall; a test may not vanish; a commit that changes the gate has to notice each planted fault of the list (RC-03.1).
- `xtask archive verify`: independent second-machine BLAKE3 re-hash of WK0 durable archive copies for `G-DATA-SNAP-00` arm `00b` (BD-038).
- `xtask check one-asupersync`: INV-RT-01 / L-4 / L-5 one `asupersync =0.7.0` package id check (BD-021).
- `xtask target-dir`, `xtask digest`, `xtask source-digest`, `xtask scan volume-paths`: `$BUILD_SSD` target derivation and source/path integrity tools (BD-021).
- `xtask receipt write|validate` and `xtask receipt fsleaf-checkout|fsleaf-row|fsleaf-write|fsleaf-combine|verify-fsleaf`: `forl.receipt.v1` and FrankenSim leaf-closure receipts (BD-021, BD-028).

`cargo run -p xtask --example units` writes `registries/units.toml` and the table of units in `crates/forl-qty/CONTRACT.md` from the one table in `forl-qty`; with `--check` it writes nothing and ends with 8 if either differs (BD-043.1). It is an example, so that the lints do not depend on `forl-qty`.

## API

The `xtask` library (`cli`, `roster`, `unsafe_lint`, `deps_lint`, `deps_source`, `check_deps`, `close_lint`, `milestone`, `refusal_lint`, `fix_routes`, `docs_lint`, `gate_lint`, `goal_lint`, `wip`, `commits`, `prepush`, `archive_verify`, `one_id`, `stack_lock`, `target_dir`, `digest`, `tree`, `receipt`, `fsleaf`) and the `xtask` binary. Exits follow §69.7: `0` clean, `2` refused / bad usage / unparseable input, `5` unreadable input, `6` ambiguous match, `8` a finding.

## Invariants

- `#![forbid(unsafe_code)]` at library and binary roots (L-11).
- No network access; filesystem writes limited to explicit output paths (`--out`, `--output`, `--ref-out`, `--append-to`, `--write-lock`) and to the file of runs (`check-forl-claims --import`). `prepush` is the exception: it checks commits out in the clone that `--root` names, plants faults there and takes them back, and writes git notes.
- `xtask` LOC is subject to `KILL-VV-CEREMONY` (15% cap of workspace Rust source LOC); registries are read through the parsers of `forl-registry` and `forl-store`. `deps_allowlist.toml` is the exception: a row without a reason is a finding (FE-17), so the lint has to read what the typed schema refuses.

## Budget

Capped (§60.3 "cap"). Lints, checks, and tests declare cores, memory, and wall time in their job manifests (§72.2 rule 8).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs", "src/main.rs"] },
  { name = "cli", paths = ["src/cli.rs", "src/cli/**/*.rs"] },
  { name = "lints", paths = ["src/budget_parity.rs", "src/check_caps.rs", "src/check_claims.rs", "src/check_deps.rs", "src/check_libm.rs", "src/check_scope.rs", "src/close_lint.rs", "src/commits.rs", "src/deps_lint.rs", "src/deps_source.rs", "src/det_tags.rs", "src/fix_routes.rs", "src/docs_lint.rs", "src/gate_lint.rs", "src/goal_lint.rs", "src/lexer.rs", "src/lifts.rs", "src/loc.rs", "src/milestone.rs", "src/one_id.rs", "src/prepush.rs", "src/readme_examples.rs", "src/refusal_lint.rs", "src/roster.rs", "src/stack_lock.rs", "src/unsafe_lint.rs", "src/wip.rs"], forbid_imports = ["cli"] },
  { name = "infra", paths = ["src/archive_verify.rs", "src/fsleaf.rs", "src/receipt.rs", "src/target_dir.rs", "src/tree.rs"], forbid_imports = ["cli"] },
]
```
