# AGENTS.md — FrankenOilRefining (FORL)

Project-local agent instructions for `franken_oil_refining`. Machine-level safety rules (no destructive commands or file deletions without explicit approval, no disturbing other agents' uncommitted changes, fail-closed `rch` offload) also apply in full.

## 1. Ground Truth, Git Policy & Starting Work

- **ALWAYS work on `main`; NEVER use git worktrees or feature branches:**
  - **Absolutely no `git worktree`** for any reason (no temporary worktrees, no isolated check worktrees, no push worktrees). All work, verification, commits, and pushes happen directly on the single canonical checkout on `main`.
  - **Never develop on side branches:** commit directly to `main`, push to `origin/main`, and keep `master` (`local` and `origin/master`) mirrored identically to `main` (`git branch -f master main && git push origin main:main main:master`).
- **Start from the beads, not guesses:** run `br ready --json`, then `br show <id> --json`. Never run bare interactive `bv` (use `bv --robot-*` flags only).
- **Modify beads only through `br`**, using optimistic writes (`--if-unchanged <updated_at>`) when editing shared issues and `br sync --flush-only` after updates.
- **Never edit `COMPREHENSIVE_PLAN_FOR_FRANKEN_OIL_REFINING.md` directly.** Edit `planning/plan_parts/*` and run in order:
  1. For a change to the Part XI bead tables only: `python3 planning/plan_parts/gen_partXI/gen.py OUT` with `OUT` in a scratch folder, then copy your own rows into `14_partXI.md`. Never write its output over that file: 14 of its rows carry review text that the generator lacks (checked 2026-12-22).
  2. `(cd planning/plan_parts && python3 check_beads.py)` (it reads the parts from the current folder)
  3. `(cd planning/plan_parts && python3 check_gates.py)` (the same)
  4. `python3 planning/plan_parts/assemble.py`
  5. `python3 -I planning/beads_conversion/export_beads.py planning/plan_parts/gen_partXI planning/beads_conversion/beads_export.json`
  6. `python3 planning/beads_conversion/check_br.py`
- **Split epics (check G7):** any bead blocking on a split epic must also block on its last child (`BD-nnn.k`).
- **Binding rulings** live in `planning/beads_conversion/logs/*_rulings_*.md`, `planning/beads_conversion/logs/P1_lead_decisions.md`, and `planning/plan_parts/LEAD_INTEGRATION_LOG.md`. Never forge or silently override `OPEN-OWN-*` / `OPEN-DATA-*` / `OPEN-R1-*` rulings (`Default` stays `Default` until an owner ADR lands).

## 2. Build, Test, and Orchestration Policy (§59.6, §60.7, BD-021, BD-026)

- **Execution hosts:** FORL builds and tests run **only** on `rch` workers and `dsr` build hosts — never on GitHub-hosted runners (`.github/workflows/` was disabled on 2026-12-01).
- **Orchestrator (§59.6 / EDR C12 / BD-026):** the one named orchestrator is `dsr`, on the owner's x86-64 Linux build host and the owner's aarch64 Mac (owner ruling of 2026-12-29, ADR-031 C). The push gate runs there, and a nightly full check may, capped at 32 core-hours. `rch` (fail-closed cargo shim) stays allowed for single builds and tests. Every verification receipt records the runner used (`verified_by`), and `forl.receipt.v1` semantics remain runner-neutral. `BD-026` stays open until its lanes run.
- **Fail-closed `rch` usage:** Never bypass `~/.rch/shims/cargo` or invoke `~/.rustup/.../cargo` directly. When workers have limited free slots, prefer explicit `-j 1` (e.g., `RCH_REQUIRE_REMOTE=1 RCH_VISIBILITY=summary rch exec -- cargo test -j 1 --locked -p <crate>`).
- **Workers do not receive `.git` or `planning/`:** Pass `FORL_SOURCE_COMMIT` when generating receipts and verify source digests locally against git. Pass `--inputs <dir>` to `xtask lint registries` when running Day-1 owner-ruling checks remotely.
- **No hardcoded mount or home paths:** Derive `CARGO_TARGET_DIR` from `$BUILD_SSD` via `. scripts/env/forl_cargo_env.sh` (`xtask target-dir`), and put bulk scratch/archives under `$BIG_SCRATCH` or operator archive mounts. Run `xtask scan volume-paths` to ensure no absolute user/volume paths enter tracked files.
- **Never push a commit that the gate has not judged:** before every push run `scripts/gate/prepush.sh COMMIT` (`xtask prepush`, RC-03.1). It judges the commit and not the working tree, in the gate's own clone on a build host: format, clippy over every target, the lints, and the tests of the changed crates and of all that depend on them.
  - Exit 0: it may be pushed. 8: it may not, and the findings say why. 6: no host has judged it, which is no pass. `git config --add forl.gateHost HOST:FOLDER` names a host for a clone.
  - What is red today stands in `xtask/push_gate.toml`, each with its count. An entry that you turn green leaves the list in the same commit. Only the owner can let one rise.
  - A test that you rename or replace needs a line in the message: `replaces-test: CRATE/PROGRAM::OLD => CRATE/PROGRAM::NEW`.
  - Ask the gate before `main` moves to the commit: a tool on this machine pushes what is committed here within minutes.

## 3. Architecture & Registry Invariants (§60.2–§60.9)

- **Layering & confinement (`xtask lint deps`, `xtask check-deps`):**
  - Layer order `S0 -> S1 -> K -> E -> V -> U -> T` (downward only; same-layer `K->K` and `E->E` edges must be declared in `registries/crates.toml` and acyclic).
  - `S0` performs no IO; durable formats live in `S0` (`forl-types`, `forl-wire`).
  - L-4 sole importers: `asupersync =0.7.0` -> `forl-runtime` only (no `sqlite` feature); `fsqlite` -> `forl-store` only; `fs-qty` -> `forl-qty` only; `fs-thermochem` -> `forl-thermo-bridge` only.
  - `#![forbid(unsafe_code)]` at every `forl-*` and `xtask` crate root (`xtask lint unsafe`).
- **Adding a dependency:** Non-FrankenSuite production crates require a row in `registries/deps_allowlist.toml` with an exact `=` pin and reason; banned crates/features in `deny.toml` fail at any depth (`xtask check-deps`).
- **Adding a crate, feature, or late edge:** Declare it in `registries/crates.toml` and schedule it in `registries/milestones.toml`, then run `xtask lint deps`, `xtask check-deps`, and `xtask lint milestone --build`.
- **Editing `registries/decision_classes.toml` or `registries/human_acts.toml`:** they are written by `python3 scripts/registry/import_authority.py` from the plan (BD-079); re-run it, then `python3 scripts/registry/plant_authority.py` for the fixtures, verify both with `--check`, and run `xtask lint registries --installed M0`.
- **Editing `registries/refusals.toml` or `registries/aliases.toml`:** Regenerate `crates/forl-types/src/refusal_catalogue_generated.rs` with `python3 scripts/registry/generate_refusals.py`, verify with `--check`, and run `xtask lint registries` and `xtask lint refusals`.
- **Durable schema freeze lock (ADR-017):** No durable schema may freeze (`Journal::freeze_schema` refuses `304 freeze_without_ruling`) until `OPEN-OWN-18` and `OPEN-R1-04` are `Ruled` with ADRs in `registries/owner_rulings.toml`.

## 4. Workspace Verification Gates (`xtask`)

Run via `cargo run --locked -p xtask -- ...` on an `rch` worker:

- `xtask lint all --gate G-WS-01` — runs all G-WS-01 online roster lints (`deps`, `check-deps`, `unsafe`, `milestone`, `close-reasons`).
- `xtask lint --list` — prints the full workspace-lint roster with owner bead status.
- `xtask lint refusals` — INV-OWN-07 code, subcase, raiser, and generated-catalogue freshness check.
- `xtask lint registries` — `forl-registry` typed load check plus compiled Day-1 owner-ruling lint.
- `xtask lint fix-routes --verbs <table>` — every refusal remedy resolves to its §60.9 route for the phase it is raised in (BD-031; human acts come from `registries/human_acts.toml`; `registries/verbs.toml` arrives with BD-196, so pass a table until then). Five findings are open for the owner (ADR-030).
- `xtask lint close-reasons` — verifies every closed bead's typed reason, evidence triple, close-time receipt, and open-blocker invariant.
- `xtask lint gates` — L-GATE registry check over `registries/gates.toml` and `.beads/issues.jsonl` (`BD-086`).
- `xtask lint goals` — every goal, scenario, bet and anti-goal of the plan has a row in `registries/goals.toml` whose beads and gates exist and whose state is earned (`RC-14`). When you close a bead that a row names, the row may claim more.
- `xtask prepush COMMIT` — may this commit be pushed? `scripts/gate/prepush.sh` runs it on a build host (`RC-03.1`). `--receipts --base REF` lists what the receipts say of each commit since `REF`.
- `python3 scripts/gate/nightly.py FOLDER` — everything once a night, in a clone of its own: all tests, all Python suites, all lints, README's commands, and every commit without a receipt of the gate (`RC-03.2`). `--plain` runs the tests without optimisation and names each that ends otherwise.
- `xtask lint docs` — README's status block is fresh and every path exists that README, CHANGELOG and this file name in a link or alone between backticks (a command line is not read); `--write` makes the block again (`RC-15`). Never edit the block by hand.
- `xtask lint wip` — rolling 7-day active allocation share two+ phases ahead, BET-18 signal, and M0/M1 deadlock check (`BD-037`).
- `xtask archive verify` — independent second-machine BLAKE3 re-hash for `G-DATA-SNAP-00` arm `00b` (`BD-038`).

## 5. Closing Beads & Epistemic Honesty (BD-022, §72.2 Rule 3)

- **Never close a bead over an open blocker** (`xtask lint close-reasons` fails exit 8). When implementation work is complete but an upstream blocker (e.g. `BD-021` aarch64 receipt) remains open, keep the bead `in_progress` and record verified progress, exact commands, and digests in a `br comments add` note.
- **Never close a positive-capability bead on a refusal-only path** and never fabricate metrics, test passes, or cross-ISA receipts.
- **Close procedure:** write the close-time receipt first (`scripts/beads/close_receipt.py`), then close with a structured reason containing `record:`, `test:` or `check:`, `blake3:`, and `receipt:blake3:`, and verify `xtask lint close-reasons` exits 0.
- **Forecast registrations are write-once:** correct only via a new registration naming the prior one in `replaces`; freeze cutoffs before drafts; dual-TSA stamp (DigiCert + FreeTSA); run `scripts/forecast/wk0_registrations.py terms` before every round.
