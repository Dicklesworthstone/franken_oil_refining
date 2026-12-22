# Reality check and bridge plan

This is the one bridge-plan document. Revise it in place; do not start another. It records what the code does, measured by
running it, against what the plan and README promise, and the work that closes the difference. The work itself lives in the
tracker (`br`), under the epic with external ref `RC`.

**Measured 2026-12-22 at commit `63608f2`** on a clean clone, native aarch64 build host. x86-64 was not run: no `rch` worker was
admissible that day. The run was a self-check, not an independent verification.

## 1. What was measured

| Check | Result |
|---|---|
| `cargo check --workspace --all-targets --locked` | **Fails.** E0283 at `crates/forl-world/examples/linefill_dispatch.rs:344`, in `main` since `4dc6365` (2026-12-06). It stops example `linefill_dispatch` and tests `scheduled_linefill` and `checkpoint` from building. Every library builds |
| Rust tests that do build | 298 binaries. 2,427 tests pass and 10 fail, one in each of 10 binaries; 9 of the 10 were re-run under cargo or have an unambiguous cause (RC-01, RC-02). Doctests pass |
| `xtask lint all --gate G-WS-01` | **Exit 5.** It was green at WK0. `forl-opt` and `forl-plan` have no `CONTRACT.md`, so L-9 cannot run |
| `xtask lint refusals` | Exit 8: 26 unregistered raiser sites added since 2026-12-04 (it was 0 at `b659a88`) |
| `xtask loc` | Exit 8: `forl-registry` 111% and `xtask` 102% of plan with no `BUDGET-AMEND`; ceremony share 17.2% against a 15% cap |
| `cargo clippy -D warnings`, `cargo fmt --check` | Both fail: at least 4 clippy errors in 3 crates; 7,920 rustfmt hunks, 75% of them in `forl-world` and `forl-flowsheet` |
| README example commands | 117 distinct. 97 exit 0, 16 end in a typed refusal, 4 cannot build. The printed numbers that were checked match README |
| Python suites | 68 files. All pass except 6 that hardcode `/dev/shm` (Linux only) and 2 that need the operator's archive |
| Speed, release build, one core | About 280 µs per settled hour on a toy plant (3 process units, 4 tanks, L0): about 1,400 refinery-years per core-hour |
| Beads | 634 issues, 20 closed. Last close 2026-12-04T02:26Z. 3 ready, all waiting on the owner |
| Commits since 2026-12-04 06:20 | 209, of which 192 name no bead |

## 2. Vision checklist

Status words: WORKING, PARTIAL, NOT_STARTED, UNPROVEN, REGRESSED. By the plan's own definition (§0.2: contract, oracle, gate, claim
row, and reachable through the `forl` CLI) **no capability is implemented yet**, because there is no `forl` binary.

| Goal | Status | Evidence | Severity |
|---|---|---|---|
| GOAL-01 every management domain | PARTIAL | Physics or planning code touches about 5 of 15 domains (unit operations, blending, oil movements, energy and emissions, planning). No `coverage.toml` | Major |
| GOAL-02 exact accounts, ledger up | PARTIAL | Mass, element and energy closure is real, and the 10⁵-step test passes. No money ledger exists | Major |
| GOAL-03 sealed truth, fitted planner | NOT_STARTED | No `forl-truth`, no `forl-plannermodel` | Critical |
| GOAL-04 honest gym | PARTIAL | Contract types only. `WorldRunner` and `ActorPort` have **no implementation**; no gym, baseline or arena crate | Critical |
| GOAL-05 agents run a whole company | NOT_STARTED | No seat acts on money; the world has no prices | Critical |
| GOAL-06 real-company path | PARTIAL | Authority checks, single-use tokens and a dev signer are tested. No daemon, no pilot | Major |
| GOAL-07 legible to agents | NOT_STARTED | No `forl` CLI, MCP server or TUI | Critical |
| GOAL-08 evidence lanes, frozen forecasts | PARTIAL | 39 registrations with two timestamps each. 11 fell due on 2026-12-16; none is captured or scored | Critical, dated |
| GOAL-09 the public record | PARTIAL | 5 of 10 captures complete, all in one copy on one disk. No crosswalk, atlas or valuation card | Critical, dated |
| GOAL-10 materials packs | NOT_STARTED | No `forl-matdb` | Minor now |
| GOAL-11 value measured | NOT_STARTED | `OwnerValue` is a name in contract types | Critical |
| GOAL-12 fidelity ladder | PARTIAL | Broad L0/L1 unit models, all synthetic and uncalibrated; none admitted against an oracle | Major |
| GOAL-13 replay and offline verify | PARTIAL | Digest chains and checkpoints exist, but the `checkpoint` test does not build. No cross-ISA replay, no `forl-verify` | Major |
| BET-02 speed (≥ 300 refinery-years per core-hour) | UNPROVEN | 1,400 on a toy leaves 4.7× headroom for a plant with about 180 components, 6 L1 units and 60 tanks | Critical |
| G-WS-01 workspace gate | REGRESSED | Green at WK0, exit 5 now | Critical |

## 3. Why finishing every open bead would not close the gap

The feature list is covered: all 20 bets, all 15 domains and all 17 North-Star scenarios map to beads by content. Five things
that are not features have no bead, or have one in a place where it cannot work.

1. **Nothing keeps `main` true.** "Never push uncompiled code" is already a written rule. It was broken on 2026-12-01 (14 commits) and
   again from 2026-12-06. A rule that failed twice needs a mechanism.
2. **The critical path cannot move.** Nearly every chain starts BD-031 → 033 → 026 → 039 → 281. BD-031's open criterion ("each remedy
   resolves to the installed verb") needs BD-196's verb registry, and BD-196 waits on BD-031. BD-026 waits on an owner ruling.
3. **The forecasts cannot be scored in time.** BD-132 scores them, but it sits behind a 37-bead chain that contains the world and the
   gym. The releases that resolve them are being published now. EIA keeps dated editions, so a late capture is possible but proves less;
   the CER file (three questions, cutoff 2027-01-04) is overwritten in place, so a missed week cannot be recovered.
4. **The code and the tracker have separated.** The physics exists while its beads read `open` and blocked, so the tracker shows neither
   progress nor duplication. BET-18's kill line (no close in the open M0/M1 blocker closure for more than 14 days) was crossed on
   2026-12-18, and nothing reported it: `lint wip` has no allocation log to read.
5. **Integration comes last.** The first season runner is 31 beads deep, the first claim 46, the M1 exit 60. The riskiest facts (speed,
   seat contracts, plan against actual) would be learned last.

## 4. Bridge plan

| Bead | Work | Closes |
|---|---|---|
| RC-01 | Make `main` compile; settle the three behavioural test failures from first principles | §3.1 |
| RC-02 | Clear the registry, contract, lint and format drift | §3.1 |
| RC-03 | A push gate and a nightly full gate on `rch`/`dsr` | §3.1 |
| RC-04 | README's 117 commands as a golden regression | §3.1 |
| RC-05 | Capture the releases that resolve round 1 | §3.3 |
| RC-06 | Resolve and score round 1; publish the misses too | §3.3 |
| RC-07 | A standing round: weekly registration, capture and scoring | §3.3 |
| RC-08 | Rulings packet for the spine: BD-031's circular criterion and the BET-18 record | §3.2, §3.4 |
| RC-09 | The first implementation of `WorldRunner` and `ActorPort`, over the native world | §3.5 |
| RC-10 | Close the money loop: plan, act, settle, compare plan with actual | §3.5 |
| RC-11 | One command that runs a paired, unscored 30-day season | §3.5 |
| RC-12 | Measure speed as a function of plant size, now | §3.5 |
| RC-13 | Reconcile code with beads; make commits name a bead | §3.4 |
| RC-14 | A goal register: every goal, scenario and bet names its beads and its proving gate | §3 |
| RC-15 | Make README, CHANGELOG and AGENTS.md true again | §3.1 |

Nothing here replaces an existing bead. RC-09 to RC-11 are provisional slices of BD-149.2, BD-159.1 and BD-101; their output is
synthetic, `gate_eligible=false`, and no gate, claim or bead closes on it.

### What makes each step a real test

- **The gate is proved on history, not on a toy.** RC-03 must fail on `4dc6365` and pass on its parent for the check it added. The
  project already holds two real defect windows (2026-12-01 and 2026-12-06), so no planted defect is needed to show that it works.
- **A wrong expected value is never edited to match the code.** RC-01 recomputes each of the three disputed numbers by hand in exact
  integers before deciding which side is wrong.
- **Leakage is tested by perturbation.** RC-10 changes hidden plant parameters that no observation has revealed and requires the plan
  to be bit-identical. A planner that reads truth fails at once.
- **The first season carries controls.** RC-11 runs four casts on the same seeds: idle, scripted, planner-driven, and an
  exposure-only foil. The foil must not beat the planner on decision value once its price exposure is separated.
- **Speed is a curve, not a number.** RC-12 fits cost against components, units and tanks, and extrapolates to the G-SP-03a plant with an
  interval. A single toy timing would say "4.7× headroom" and mislead.
- **One release week is one observation.** Eleven questions resolved by one WPSR release share one shock. RC-06 reports them as one
  block, and prints no skill claim from round 1.
