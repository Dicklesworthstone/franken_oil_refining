# R4: Runtime, suite substrate, numerics, the suite "gym" pattern, and sibling boundaries

| Field | Value |
|---|---|
| Research track | R4: asupersync and the franken-suite substrate; numerics; the suite gym pattern; boundaries with chemistry, pipelines, railroads |
| Project | FrankenOilRefining (`franken_oil_refining`) |
| Date | 2026-11-27 (all HEADs read that day) |
| Baseline re-verified | franken_mining `planning/research/R2_runtime_and_substrate_survey.md` (snapshot 2026-10-28), `R3_numerics_ml_perception_survey.md`, `R8_numerics_symbolic_stack.md`; mining plan §26, §27, §29, §30, §31.4 @ `1d9159a9` |
| Posture | Read-only on every sibling repo. This file is the only artifact written. |

**Labels.**
- **FACT** means the statement was read in a file at the stated location: `path:line @ commit`, or `path:line (mtime)` for repos without git.
- **INFERENCE** means reasoning or a recommendation.
- Test counts are crude `#[test]` ripgrep counts and indicate only scale.
- Parts of the numerics, substrate, chemistry and gym surveys were read by parallel sub-readers. I spot-checked the load-bearing claims (linprog, solve_ivp kinds, network simplex, fastmcp pin, chemistry spine lines) against source myself.

**Abbreviations.**
- Suite: AS = asupersync, fsqlite = frankensqlite, fgdb = frankengraphdb, ftui = frankentui, fsci = frankenscipy, fnp = franken_numpy, fp = frankenpandas, fj = frankenjax, ft = frankentorch, fsym = frankensympy, fnx = franken_networkx, FA = franken_accounting.
- Sibling projects: FSS = franken_surveillance_system, FTX = franken_textiles, fchem = franken_chemistry.
- Domain: LP = linear program, MILP = mixed-integer LP, QP = quadratic program, NLP = nonlinear program, DAE = differential-algebraic equation, EOS = equation of state, DES = discrete-event simulation.

---

## 0. Executive summary

1. **asupersync is at 0.7.0 and published. Mining's plan pins 0.5.0, two minor versions behind.**
   - FACT: tag `v0.7.0` is `d6364ac47` (2026-11-21). HEAD `9c64d5d89` (2026-11-27) is 197 commits past it (`git log v0.7.0..HEAD`).
   - FACT: all ten workspace crates (asupersync, macros, browser-core, tokio-compat, zstd, conformance, franken_kernel, franken_evidence, franken_decision, frankenlab) are at 0.7.0 (`CHANGELOG.md:20-31`). The 0.7.0 crate file is in the local cargo registry cache.
   - FACT: the five defects in mining §31.4 resolve as follows:
     - (a) the `open_child_region` capability escalation was **fixed in 0.6.0**;
     - (b) the all-zero macaroon signature was **fixed in 0.6.0**;
     - (c) legacy third-party caveat stripping is **unchanged**, but a protected-delegation API now exists;
     - (d) plaintext ATP is **refused off loopback by the CLI** since 0.6.0;
     - (e) durable ATP journaling **shipped in 0.6.0**, and QUIC resume in 0.6.2.
   - FACT: 0.6.0 also closed R2's "ambient I/O" gap. I/O without the IO capability now fails with `ASUP-E009`. Poll quotas and budget deadlines are now enforced in the production runtime, not only in the lab.
2. **The suite has split into four asupersync universes: 0.7.0, 0.6.2, 0.6.0 and 0.5.0.**
   - Only one `Cx` type can exist per build graph.
   - The 0.7.0 universe holds fsqlite HEAD (not yet released on 0.7.0), ftui 0.11.x, fnx, fnp, ft, frankenfs and franken_robotics.
   - fastmcp 0.14.0 and frankensearch 0.8.0 are on 0.6.2, fgdb is on 0.6.0, and FA is on 0.5.0.
   - franken_chemistry has already committed to "one asupersync package id per workspace (0.7.0)". INFERENCE: refining should make the same choice. It should run MCP, FA and fgdb as separate processes until they move, and co-sign chemistry's upstream ask UA-19.
3. **FrankenMining does not link asupersync at all.**
   - FACT: no `crates/*/Cargo.toml` in mining names asupersync, and its `Cargo.lock` has no asupersync entry. The pin `asupersync_pin = "=0.5.0"` exists only as workspace metadata (`franken_mining/Cargo.toml:74-75 @ 1d9159a9`).
   - FACT: mining's "LabRuntime" is its own DES in `fmine-lab` (`crates/fmine-lab/src/runtime.rs:1-3`).
   - INFERENCE: the model project's runtime chapter is aspirational. Refining must decide explicitly what asupersync's real `LabRuntime` does and what a domain clock does. §2.7 recommends a split.
4. **LP and MILP exist in the suite, but only for small, dense problems.** No suite solver is fit for refinery planning.
   - FACT: `fsci-opt::linprog` is a dense, bounded primal revised simplex, plus a Mehrotra interior-point method (IPM) with crossover. It has no presolve and does not link HiGHS.
   - FACT: `fsci-opt::milp` is best-bound branch-and-bound over dense rows, with a default of 2,048 nodes and no cuts.
   - FACT: `fmine-lp` is a sparse restarted PDHG (PDLP) with a certified dual bound and MPS I/O. It is first-order (approximate) and has no MILP or QP.
   - FACT: **no QP solver exists anywhere.** A refinery planning engine (sparse simplex with presolve and warm start, successive LP or distributive recursion for pooling and blending, B&B over it, and a QP for model-predictive control) is the largest numerics build.
5. **Stiff ODEs are covered, but DAEs are absent suite-wide.**
   - FACT: fsci BDF, Radau and LSODA track SciPy, with sparse and banded Jacobians, events, a stepwise API and `solve_ivp_many`. Events and Jacobians are plain `fn` pointers, not closures.
   - FACT: no repo has a mass-matrix or index-1 DAE integrator. frankensim's DAE causalization is a schema only. Dynamic columns, drums and heat-exchanger networks need a DAE integrator that refining must build or commission.
6. **Thermodynamics lives in FrankenSim `fs-thermochem`, not in chemistry.**
   - FACT: it provides a Peng–Robinson PT flash with stability test (up to 64 components), NASA-9 data, Gibbs minimization, NRTL and UNIQUAC sources, and elementary, third-body and Troe kinetics algebra.
   - FACT: it has **no petroleum characterisation, pseudo-components, SRK, Grayson–Streed or free-water VLLE flash**. It has no integrator, and it refuses fractional-order global rate laws.
   - INFERENCE: all of these are refining-owned or co-filed upstream asks.
7. **No gym is implemented anywhere in the suite.**
   - There are four design lineages: robotics `VecEnv` plus Arena; chemistry campaign → study → protocol run; FSS `QL-AGENT-001` missions; and mining sealed synthetic truth.
   - The only working code is mining's `fmine-gen` sealed-truth scoring harness.
   - Chemistry *demoted* RL stepping because "no state persists between decisions". INFERENCE: refining has abundant carried state (tanks, catalyst activity, linefill, contracts, cash), so it needs **both** a stepping core and the campaign and evaluation machinery.
8. **Chemistry boundary** (INFERENCE, §8).
   - Refining consumes EOS, flash and kinetics algebra from FrankenSim directly, not from chemistry, through its own single bridge crate and its own worker process.
   - Refining owns petroleum identity (assays, pseudo-components, stream states), unit operations, blending, planning, catalysts as assets, and base-oil production.
   - Chemistry owns molecules, polymers and finished-formulation design.
   - Hand-offs happen at the *grade* level, through matdb packs with claim-class discipline.
9. **Pipelines and rail boundary** (INFERENCE, §9).
   - Split on custody and contract, not on steel. The refinery company is the shipper of record. Carrier-side scheduling, tariffs, quality banks and demurrage belong to the sibling projects.
   - The two sides couple only through typed exchange records: `Nomination`, `Allocation`, `CustodyTicket`, `LinefillPosition`, `TariffRef`, `CarEvent` and `DemurrageInvoice`. In the gym these behave as stochastic exogenous services.
10. **Avoid naming collisions** (INFERENCE).
    - Do not reuse chemistry's codenames. "Assayer" (claim authority in chemistry) and "Crucible" (processing in mining) are the tempting ones.
    - Do not use chemistry's `fchem` prefixes, its "ProcessRoute" or "Protocol" semantics, or unprefixed property keys such as `flash_point`.
    - `foil-` reads naturally as a crate prefix but collides with chemistry's "foil materials", its null-comparator term. A `frefine-` prefix is suggested for the owner to rule on.

---

## 1. Repository state at HEAD (2026-11-27)

| Repo | Version (main crate) | HEAD | Last commit | Git |
|---|---|---|---|---|
| asupersync | 0.7.0 (tag `v0.7.0` = `d6364ac47`, 2026-11-21) | `9c64d5d89` | 2026-11-27 | yes |
| frankensqlite | fsqlite 0.5.1 | `9433883bb` | 2026-11-27 | yes |
| frankengraphdb | fgdb 0.0.1 (`publish = false`) | `2be9e1312` | 2026-11-25 | yes |
| frankensearch | facade 0.8.0; components 0.5.0; fsfs 1.13.0 | `b2793dd2` | 2026-11-27 | yes |
| frankentui | ftui 0.11.1 | `50f14149` | 2026-11-27 | yes |
| fastmcp_rust | `fastmcp-rust` 0.14.0 | `83e91863` | 2026-11-22 | yes |
| frankenredis | 0.3.0 | `da7634508` | 2026-11-27 | yes |
| frankenfs | ffs-* 0.1.0 (tag v0.2.0) | `6f9f613a6` | 2026-11-27 | yes |
| frankengit | fgit-* pre-release | `cec31643` | 2026-11-27 | yes |
| frankenterm | 0.15.21 | `24f6b7bb0` | 2026-11-25 | yes |
| franken_accounting | fa 0.0.1 | `86f817fa` | 2026-11-27 | yes |
| frankensim | 0.0.1 (195 `fs-*` crates) | `fa79f7eb05` | 2026-11-27 | yes |
| frankenscipy | 0.5.1 (19 `fsci-*` crates) | `f2545c6b0` | 2026-11-27 | yes |
| franken_numpy | 0.6.0 | `9e586244` | 2026-11-27 | yes |
| frankenpandas | 0.7.1 | `472ee911e` | 2026-11-27 | yes |
| frankenjax | 0.1.0 | `fa93fb77` | **2026-10-26** (stale) | yes |
| frankensympy | 0.1.0 | `62d3fbbc` | 2026-11-27 | yes |
| franken_networkx | 0.4.1 | `16d42659c` | 2026-11-26 | yes |
| frankentorch | 0.1.0 (ft-core 0.1.1) | `f1acdad7` | 2026-11-27 | yes |
| franken_lean | 0.0.0 crates | `7206b57be` | 2026-11-27 | yes |
| franken_engine | 0.1.0 | `7dcfc34de` | 2026-11-27 | yes |
| franken_nlp | 0.1.0 | `09a6684f` | 2026-11-27 | yes |
| frankenmermaid | 0.6.1 | `e86ca75a` | 2026-11-27 | yes |
| franken_markdown | 0.9.0 | `4405893d` | 2026-11-27 | yes |
| franken_manim | 0.5.0 | `ff1ff8b0` | 2026-11-27 | yes |
| franken_mining | 0.1.0 (41 crates) | `1d9159a9` | 2026-11-27 | yes |
| franken_robotics | 0.0.1 | `4ae4b6ee` | 2026-11-27 | yes |
| franken_surveillance_system | 0.0.1 (27 crates) | `130144e84` | 2026-11-27 | yes |
| franken_textiles | 0.1.0 | `08c89781` | 2026-11-27 | yes |
| franken_agent_detection | 0.4.1 | `d42184d` | 2026-11-27 | yes |
| franken_chemistry | planning only | — | `PLAN_SPINE.md` mtime 2026-11-27 17:24 | **no** |
| franken_pipelines | deep research only | — | 2026-11-27 13:33 | **no** |
| franken_railroads | deep research only | — | 2026-11-25 15:01 | **no** |
| franken_forestry | deep research plus empty planning directories | — | 2026-11-25; directories created 2026-11-27 17:45 | **no** |

FACT: the versions come from each repo's `Cargo.toml` (the crate-level one for workspaces), and the dates from `git log -1 --format='%h %cs'`.

---

## 2. Part A1: asupersync 0.7.0 at HEAD

### 2.1 Release history since the mining survey

| Tag | Commit | Date | Theme (FACT, `asupersync/CHANGELOG.md` @ 9c64d5d89) |
|---|---|---|---|
| v0.5.0 | `78b64636e` | 2026-09-12 | The mining and FA pin. Capability-preserving context install, QUIC reclamation (`:53-56`). |
| v0.6.0 | `f9e5c17e4` | 2026-11-01 | About 3,000 commits. Durability: ATP journaling and resume, protected macaroon delegation, bounded clock capture and replay. Six breaking changes (`:43-52`, `:468-560`). |
| v0.6.1 | — | 2026-11-01 | Packaging-only fix (`:38-42`). |
| v0.6.2 | `a5d23e8dd` | 2026-11-02/03 | QUIC retransmission-storm fix, opt-in QUIC resume, outbound work for distributed nodes (`:32-37`, `:384-450`). |
| v0.7.0 | `d6364ac47` | 2026-11-21 | 415+ commits. Scoped native gRPC, HTTP/3 CONNECT, ATP v2 commitments, **task-causal Lab DPOR**, exact causality for Notify/Semaphore/OnceCell/Barrier/RwLock, signed CLI binaries. Minor bump only because nine types lost `UnwindSafe`. No removed public items (`:20-31`, `:246-270`). |
| Unreleased | HEAD | 2026-11-27 | `JoinSet::join_next_cancellable`; borrowed caller state in transaction callbacks (`with_sqlite_transaction_with_state` and the PostgreSQL and MySQL equivalents); `TransactionReplaySafety`; PostgreSQL, MySQL and SQLite cancellation and cleanup fixes (`:111-244`). |

Corrections to R2:
- FACT: R2 said "v0.6.0 dated 2026-10-16 in CHANGELOG; local tags end at v0.5.0" (R2:56). The CHANGELOG now dates v0.6.0 to 2026-11-01, and tags v0.6.0 through v0.7.0 exist locally.
- FACT: the asupersync mega-skill's "Release and Live-HEAD Status" card says it was "Last reconciled: 2026-09-23" and still claims "crates.io lists asupersync 0.5.0" and that "0.6.0 on main is unpublished" (`asupersync/skills/asupersync-mega-skill/references/SOURCE-MAP.md:42-51`). The card is stale. The globally installed copy at `~/.claude/skills/asupersync-mega-skill/` differs from the repo copy in four files.
- INFERENCE: agents planning refining must not take version facts from the skill card.

Toolchain:
- FACT: `rust-toolchain.toml` pins `nightly-2026-08-31` (`asupersync/rust-toolchain.toml`).
- FACT: default features build on stable 1.95+. The only nightly-only feature is `?` on `Outcome` (`nightly-outcome-try`) (`README.md:897-920`).
- FACT: the licence is "MIT + OpenAI/Anthropic Rider" (README badge, line 11). As R2 noted, the refining licence choice should take this into account.

### 2.2 Behaviour changes since 0.5.0 that a refinery gym would observe

All FACT, `asupersync/CHANGELOG.md` @ 9c64d5d89, v0.6.0 section.

| Change | Line | Consequence for a gym (INFERENCE) |
|---|---|---|
| A child region keeps its opener's capability set. `ChildRegionOpening<Caps>`, and `child.cx()` is `Cx<Caps>`. | 771-786 | A kernel handed `Cx<cap::None>` can no longer escalate. Capability narrowing is now a real type-level control. |
| I/O without the IO capability is refused with `io::ErrorKind::PermissionDenied` / `IoCapabilityDenied` `[ASUP-E009]` (TCP, UDP, Unix sockets, DNS, `fs`, `File::open`, `process::Command::spawn`, signals, HTTP client) | 1002-1020 | A plant-step or scoring region without IO cannot touch the network or disk, even through no-`Cx` entry points. This is the control that stops agent-controlled code from exfiltrating sealed truth. |
| The production runtime enforces explicit poll quotas (`CancelKind::PollQuota`) | 980-1000 | A `Budget::with_poll_quota` that holds in lab tests now holds in production. Gym episode and solver budgets can rely on it. |
| Budget deadlines are enforced when they pass, through one armed timer per task with a deadline. Deadlines are instants on the runtime clock, whose zero is the first clock read; use `Budget::tightened_by_timeout` for relative timeouts. | 1045-1069 | Episodes and solver jobs parked in a channel wait are now cancelled on time. Use relative timeouts, never absolute `with_deadline_at_secs`. |
| Adaptive cancel preemption is opt-in; the fixed streak limit of 16 is the default | 1022-1043 | The lab and production cancel lanes now behave the same by default. |
| `RuntimeBuilder` starts with an on-demand blocking pool | 1071 | — |
| A race drains what its losing branches spawned | 1105 | Racing "LP solve versus heuristic" is safe: the loser's subtasks are drained. |
| `spawn_blocking` without a runtime no longer detaches its thread (GitHub #80) | (v0.6.0 Fixed) | — |
| A long task poll no longer stalls other connections' I/O (reactor standby, `T` = 250 µs) | (v0.6.0 Fixed) | CPU-heavy plant steps on the same runtime no longer starve MCP or CLI I/O, although `scoped_cpu` or a separate worker is still preferable. |

FACT: 0.7.0 itself reports "zero removed public items … zero breaking additions" against v0.6.2 (`CHANGELOG.md:254-268`). INFERENCE: moving from 0.6.2 to 0.7.0 is cheap for consumers. The obstacle is the `Cx` type identity, not the API.

### 2.3 What mining's §31.4 defects became

Mining's table is at `franken_mining/COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENMINING.md:7022-7050 @ 1d9159a9`.

| Mining defect at 0.5.0 | Status at 0.7.0 / HEAD | Evidence (FACT) | Residual mitigation for refining (INFERENCE) |
|---|---|---|---|
| (a) `Cx<cap::None>` → `open_child_region` → `Cx<cap::All>` | **Fixed in 0.6.0** (breaking: `ChildRegion<Caps>`) | `CHANGELOG.md:771-786`; a `compile_fail` doctest at `src/cx/cx.rs:5005-5026`; bead `asupersync-cwxavr` **closed** | Keep a cheap `check-caps` lint as defence in depth. It is no longer load-bearing. |
| (b) `MacaroonKeyRing::verify` accepts an all-zero signature with no retired key | **Fixed in 0.6.0** (43aca3a0d) | `CHANGELOG.md:515-516` | Keep the regression test. |
| (c) Legacy third-party caveats can be stripped by the third party | **Unchanged** (by design, for compatibility). The new protected profile is `MacaroonToken::add_protected_third_party_caveat` plus `verify_with_protected_discharges_for_identifier` (XChaCha20-Poly1305, identifier-bound AAD) | `CHANGELOG.md:497-514`; umbrella bead `asupersync-s45073` **open**, with LOW items L2 (65 caveats serialize but cannot parse), L3 (no type tag in the HMAC chain), L5 (attenuated spawn tokens always denied, fail-closed) and L6 (`SecurityConfig` `Debug` prints `auth_key_seed`) (`:643-650`) | Use first-party caveats only, or the protected API only. Never `Debug`-log `SecurityConfig`. |
| (d) Plaintext ATP-over-TCP not refused off loopback; unauthenticated manifest | **CLI refuses since 0.6.0** unless `--allow-plaintext` | `CHANGELOG.md:737-752` | The manifest is still unauthenticated on plaintext TCP. Use QUIC (`--transport quic`) only. |
| (e) Durable ATP journaling is a 0.6.0 feature | **Shipped in 0.6.0**. Opt-in QUIC resume came in 0.6.2: Unix receiver, at most 4,096 chunks of 256 KiB (1 GiB), 4 journal generations | `CHANGELOG.md:43-46`, `:394-412` | Only relevant if scenario packs or episode archives move between hosts. |
| R2 gap: "I/O entry points take no `Cx`; ambient" | **Fixed in 0.6.0** (ASUP-E009) | `CHANGELOG.md:1002-1020`; bead `asupersync-issue65-criticisms-kpmoy5.5` **closed** | — |
| R2 gap: production ignored poll quotas | **Fixed in 0.6.0** | `CHANGELOG.md:980-1000` | — |
| New in 0.6.0: `RuntimeBuilder::with_spawn_authorization_key` is checked only by `RuntimeState::create_task_with_auth`, not by `Cx::spawn`, `Scope::spawn*` or handle spawns | Documented limitation | `CHANGELOG.md:517-519` | Do not treat spawn authorization keys as a security boundary for agent code. Use capability rows and process isolation. |

FACT: mining's GATE-PIN-06 rule was "FrankenMining moves to 0.6.x only when fgdb, FA and fastmcp have moved" (`mining plan:7046-7048`). None of the three is on 0.7.0 today (§3).

### 2.4 Open correctness boundaries at HEAD

From the live tracker at `asupersync/.beads/issues.jsonl` @ 9c64d5d89 (FACT). Totals: 722 open, 206 in progress, 31 blocked, 11,678 closed.

| Bead | Status | Meaning | Gym relevance (INFERENCE) |
|---|---|---|---|
| `asupersync-wcc1f5` | open | `drain_root_region` can report `Quiescent` while a parked cancel batch is unpublished. Wait on `is_quiescent()` (also `CHANGELOG.md:669-673`). | Episode teardown must check `is_quiescent()` before writing the "episode closed" record. |
| `asupersync-909482` | in progress | Task completion runs callbacks or wakers under the runtime lock | Never run user or agent callbacks from completion hooks. |
| `asupersync-52hxjz` | open | Lab oracle census. FACT: the README says 12 of 24 built-in oracles are fed from runtime state, and the rest "pass without having checked anything" (`README.md:351-366`; `src/lab/oracle/registry.rs:160-181`). The bead title still says "8 of 24". | Only the 12 fed oracles count as evidence in gym protocol tests (task leak, obligation leak, quiescence, loser drain, finalizer, region tree, deadline monotonicity, cancellation protocol, cancel correctness, DOWN order, supervision, reply linearity). |
| `asupersync-2qas9c` | in progress | ATP delta resync can hang | Avoid ATP delta mode. |
| `asupersync-bi2462.12` | open | Distributed C3: snapshot, membership and remote lifecycle through public APIs. "Multi-process partition and restart acceptance is still open" (`CHANGELOG.md:416-424`). | Do not build a distributed arena on `NativeRemoteRuntime` yet. |
| `asupersync-bi2462.39` | open | No public region-heap allocation API | — |

FACT, README maturity statements still true at HEAD:
- cancellation bounds hold "on covered, cooperative paths; non-cooperative code and foreign calls do not acquire a universal shutdown bound" (`README.md:36-44`);
- remote deployment has open concerns: "Dynamic plugins or code shipping, route persistence, restart-durable idempotency, and production WAN reliability remain open" (`README.md:1530-1534`).

### 2.5 The asupersync API surface a refinery gym would use

All names are FACT at `9c64d5d89` (file references given); "use in gym" is INFERENCE.

| Concern | Exact API | Source | Use in the refinery gym |
|---|---|---|---|
| Runtime bootstrap | `#[asupersync::main]`; `RuntimeBuilder::{current_thread, low_latency, high_throughput}`; `Runtime::request_cx_with_budget`; `Cx::current()` | skill `SOURCE-MAP.md:88`; `CHANGELOG.md:690-696` | `frefined` daemon. Never `Cx::for_testing`/`for_request` in production; they are gated by `test-internals` (`CHANGELOG.md:681-697`). |
| Capability rows | `Cx<Caps>`, `CapSet<SPAWN,TIME,RANDOM,IO,REMOTE>`, `cap::All`, `cap::None`, `Cx::restrict::<NewCaps>()` (zero-cost; `NewCaps: SubsetOf<Caps>`), `cx::wrappers::narrow` | `src/cx/cx.rs:1617-1625`; `src/cx/wrappers.rs:181` | Plant kernels get no IO, no REMOTE and no ambient TIME or RANDOM. Seeds and times are inputs. |
| Time and entropy | `Cx::now()` (needs `HasTime`); `Cx::random_u64`, `random_bytes`, `entropy()` (need `HasRandom`) | `src/cx/cx.rs:3366-3375`, `:3912-3965` | Only the scenario seeder region holds RANDOM; the episode clock region holds TIME. |
| Calendar | `asupersync::time::UtcTimestamp`, `UtcClock`, `UtcCalendar`, RFC 3339 parsing. "Calendar time remains separate from the runtime's scheduling clock (`types::Time`)." | `README.md:1028-1081` | Contract dates and settlement calendars. Supply the clock explicitly in deterministic runs. |
| Regions and tasks | `Cx::spawn`, `Cx::spawn_in(&scope, …)`, `Cx::spawn_local` (needs a worker-local lane), `Cx::open_child_region(ChildRegionSpec::inherit())`, `Scope`, `JoinSet` (`join_next`, `join_all`, `cancel_all`; HEAD adds `join_next_cancellable`), `TaskHandle::join` | `src/cx/cx.rs:5027`, `:5507`, `:5717`, `:6182`; `CHANGELOG.md:115-121` | One `EpisodeRegion` per episode; agent sessions are child regions. |
| Budgets | `Budget{deadline, poll_quota, cost_quota, priority}`; `meet` (tighter wins); `Budget::INFINITE`; `with_poll_quota`; `tightened_by_timeout`; `remaining()`; `Cx::scope_with_budget`; `Cx::budget()` | `src/types/budget.rs:177-200`; `src/cx/cx.rs:2760`, `:5087`; `README.md:972-985` | `cost_quota` = simulated steps or solver iterations (fair across hosts). Wall deadline = safety envelope only. |
| Cancellation | `cx.checkpoint()`, `checkpoint_with(msg)`, `is_cancel_requested()`, `masked(..)`; `CancelKind::{User, Timeout, Deadline, PollQuota, CostBudget, FailFast, RaceLost, ParentCancelled, ResourceUnavailable, Shutdown, LinkedExit}`; `Outcome<T,E> = Ok \| Err \| Cancelled(CancelReason) \| Panicked` (severity `Ok < Err < Cancelled < Panicked`) | `src/cx/cx.rs:2908`, `:3023`, `:3203`; `README.md:957-1008` | A cancelled solver returns its incumbent plus bound under `masked` finalization. An episode outcome maps directly to the scorecard's `invalid` and `refused` columns. |
| CPU parallelism | `Cx::scoped_cpu(worker_cap, \|s\| …)` → `CpuCx` with `spawn` and `checkpoint`. Scoped OS threads borrow run-local state and observe cancellation and budgets. Built "for the FrankenSim TilePool class of consumer". | `src/cx/scoped_cpu.rs:1-60`, `:195-264`, `:362` (added `fa371dcf2`, 2026-07-11) | The right primitive for flowsheet or LP kernels that fork and join within a step. Determinism still depends on reduction order (§5). |
| Two-phase channels | `mpsc`, `oneshot` (`tx.reserve(&cx).await?.send(v)`; dropping a permit aborts), `broadcast`, `watch`, `session` (reply as a linear resource) | `README.md:1781-1796` | Agent action submission is a reserve → validate → commit `SendPermit`, the robotics E-5 "check before mutate" rule as an obligation. |
| Sync | `Mutex`, `RwLock`, `Semaphore` (permit = obligation), `Barrier`, `Notify`, `OnceCell`, `Pool`; deterministic under the lab | `README.md:1798-1829` | A semaphore admits concurrent episodes per agent (capacity tickets). |
| Obligations | `ObligationKind = SendPermit, Ack, Lease, IoOp, SemaphorePermit, Transaction`; "region close requires all obligations resolved"; `obligation_leak` oracle | R2:101; `README.md:1812-1825` | Durable domain obligations sit on top (§2.8). |
| Supervision (Spork) | `AppSpec`, `CompiledSupervisor::bind_managed` (one-for-one, one-for-all, rest-for-one, intensity and backoff), `ManagedSupervisorReport{restart_storm_detected}`, GenServer, monitor, link, registry name leases | `README.md:2302-2337`; `CHANGELOG.md:546-548` | Daemon topology. A writer is never silently restarted onto a torn log (mining §26.7). |
| Deterministic lab | See §2.6 | `src/lab/config.rs`, `src/lab/runtime.rs` | Protocol and concurrency tests of the gym daemon. |
| Suite tripod | `franken_kernel` 0.7.0 (`TraceId`, `DecisionId`, `PolicyId`, `SchemaVersion`, plus its **own** `Budget` and `Cx<'a, C: CapabilitySet = NoCaps>`); `franken_evidence` (`EvidenceLedger`, `EvidenceLedgerBuilder`); `franken_decision` (`LossMatrix`, `Posterior`, `FallbackPolicy`, `DecisionContract`, `DecisionAuditEntry`, `DecisionOutcome`, `EvalContext`, `evaluate`); `frankenlab` ("record, replay, and minimize concurrency bugs") | `franken_kernel/src/lib.rs:70-528`; `franken_evidence/src/lib.rs:62-457`; `franken_decision/src/lib.rs:247-916`; `frankenlab/Cargo.toml` | DecisionCards for agent-facing decisions (turnaround timing, crude purchase) and evidence-ledger rows for scoring explanations. Always say which `Cx` is meant. |
| Databases | `sqlite` feature = C rusqlite 0.43 on the blocking pool, **not fsqlite** (`CHANGELOG.md:351-355`); native PostgreSQL and MySQL | `CHANGELOG.md:351-355`; R2:127 | Do not enable AS `sqlite`. Use fsqlite directly (§4.1). |

### 2.6 LabRuntime: what determinism it gives and what it does not

FACT (`src/lab/config.rs:110-232 @ 9c64d5d89`): `LabConfig` has the following fields and builders:
- `seed` (scheduling) and `entropy_seed` (capability randomness; defaults to `seed`; `.entropy_seed(n)` decouples them);
- `worker_count` (virtual workers, "does not spawn threads");
- `panic_on_obligation_leak`, `trace_capacity`, `futurelock_max_idle_steps`, `panic_on_futurelock`, `max_steps`;
- `chaos: Option<ChaosConfig>`, set with `with_light_chaos`, `with_heavy_chaos`, or `ChaosConfig::new(seed).with_delay_probability(..).with_cancel_probability(..)`;
- `replay_recording`, set with `with_default_replay_recording`;
- `auto_advance_time`, described as "a 24-hour wall-clock scenario completes in <1 second";
- `enable_cancellation_oracle` and `with_oracles(&[..])`.

`LabConfig::from_time` is deprecated as "NON-REPLAYABLE" (`config.rs:22-26`, `:233-248`).

FACT (`src/lab/runtime.rs @ 9c64d5d89`), `LabRuntime` methods:
- construction: `new(config)`, `new_with_task_causality(config)`, `with_seed(seed)`;
- running: `run_until_quiescent()`, `run_until_idle()`, `run_with_auto_advance() -> VirtualTimeReport`, `run_until_quiescent_with_report()`, `report() -> LabRunReport`;
- clock control: `advance_time(nanos)`, `advance_time_to(t)`, `advance_to_next_timer()`, `next_timer_deadline()`, `pause_clock`, `resume_clock`, `inject_clock_skew`;
- inspection: `is_quiescent()`, `check_invariants()`, `chaos_stats()`, `certificate() -> &ScheduleCertificate`;
- forced schedules: `start_forced_schedule_recording`/`finish_forced_schedule_recording`, `run_forced_schedule`, `run_forced_schedule_candidate`;
- production replay: `replay_production_schedule`, `replay_production_schedule_prefix`, `recorded_production_schedule`;
- crash packs: `build_crashpack_for_report`, `write_auto_crashpack_for_report`.

These are at lines 2473-4781. Tasks are created through the public `state: RuntimeState` and `scheduler` fields:
```
let region = runtime.state.create_root_region(Budget::INFINITE);
let (task_id, _h) = runtime.state.create_task(region, Budget::INFINITE, fut)?;
runtime.scheduler.lock().schedule(task_id, 0);
runtime.run_until_quiescent();
```
(`examples/chaos_testing.rs:93-111`).

The one-call helper is `run_async_under_lab(seed, |cx| async { … }) -> (T, LabRunReport)`. It panics, writing an auto crash pack, on task failure, oracle failure, an invariant violation or non-quiescence (`runtime.rs:6360-6440`). `LabRunReport` carries:
- `seed`, `quiescent`, `now_nanos`;
- `trace_fingerprint` ("Canonical fingerprint of the trace equivalence class (Foata / Mazurkiewicz)");
- `trace_certificate`, `oracle_report`, `invariant_violations`;
- the temporal and refinement-firewall fields (`runtime.rs:1711-1751`).

`SporkHarnessReport` (schema v3) adds `config_hash`, `verdict` and crash-pack links (`runtime.rs:2150-2215`).

What the lab guarantees (FACT, `README.md:351-366`, `:525-535`): virtual time; "same seed → same execution"; trace capture and replay; DPOR-style exploration with Foata dedup; 12 runtime-fed oracles; deterministic synchronization primitives; "'Same seed, same behavior' holds end-to-end". 0.7.0 adds task-causal DPOR and rejects incomplete trace captures (`CHANGELOG.md:296-341`).

What the lab does **not** give (INFERENCE, from the facts above and §5):
1. **Numeric determinism.** The lab orders *tasks*. It does nothing about platform-libm transcendentals, rayon or thread-scoped reductions in fsci or fnp, or `HashMap` iteration. Those are the gym's problem; mining §29.3 is the template.
2. **Cross-version trace stability.** 0.7.0 changed DPOR and causality tracking. A trace fingerprint is a fingerprint of a schedule equivalence class *under a given asupersync version*. A leaderboard whose replay must hold across runtime upgrades cannot use `trace_fingerprint` as its episode identity.
3. **A production episode engine.** The skill says so directly: "Exact `ForcedSchedule` files are bounded Lab replay evidence, not production scheduler control" (`SKILL.md`, Proof rules). `run_async_under_lab` is a test contract that panics on failure.
4. **Deterministic `scoped_cpu` threads.** They are real OS threads joined before return. The result is deterministic only if the kernel's reduction is.

Precedents agree:
- FACT: robotics uses the lab "for daemon and protocol testing: seeded schedules, fault injection, minimized replay fixtures", not for physics stepping (`franken_robotics/COMPREHENSIVE_PLAN_FOR_FRANKEN_ROBOTICS.md:23305-23316 @ 4ae4b6ee`).
- FACT: chemistry makes kernels Cx-free, with `&mut dyn Checkpoint` and `KernelBudget{wall, steps, bytes}` (`franken_chemistry/planning/brenner/analyses/B1_substrate_and_consumption.md:397`, mtime 2026-11-27 14:22).

### 2.7 The mining precedent: asupersync named everywhere, linked nowhere

- FACT: `franken_mining` has 41 crates (`ls crates`). None names asupersync in its `Cargo.toml`, and `Cargo.lock` has zero `name = "asupersync"` entries. The workspace metadata declares `sole_async_runtime = "asupersync"` and `asupersync_pin = "=0.5.0"` (`franken_mining/Cargo.toml:72-75 @ 1d9159a9`).
- FACT: `fmine-lab` describes itself as a "Deterministic virtual-time `LabRuntime`, seeded schedule replay (`0..999`), and Dynamic Partial-Order Reduction (DPOR) explorer". It uses `fmine_core::rand::PhiloxStream` and `fmine_runtime::WallClock` (`crates/fmine-lab/src/runtime.rs:1-12`).
- FACT: mining plan §26.6-26.7 nonetheless describes an asupersync region tree with `CapSet` rows, `#[lab_test]` suites and asupersync oracles (`mining plan:5945-6025`).
- INFERENCE: at its current stage the model project is a synchronous, domain-first codebase whose runtime chapter has not yet been bound to code. Refining should not copy the region tree as if it had been proven.
- **Recommendation.** Make "the first asupersync-linked crate compiles, with exactly one package id" a month-1 gate. Keep a domain DES clock (Cx-free, integer ticks, Philox streams) as the episode-time authority. The DES clock carries leaderboard determinism. The asupersync lab carries concurrency and protocol correctness.

### 2.8 Proposed refinery runtime posture

All INFERENCE. It adapts mining §26.6 and chemistry's single-Cx-owner rule (INV-SUB-04) to 0.7.0 semantics.

```text
GymProcessRegion(frefined)                                         supervisor: rest_for_one
├── LedgerRegion          CapSet<0,1,0,1,0>  single writer: hash-chained episode/step log; fsqlite projection
├── ScenarioVaultRegion   CapSet<0,0,0,1,0>  scenario catalog + sealed truth; only ScoringRegion may open seals
├── ArenaRegion                                                    one_for_one
│   └── EpisodeRegion{episode_id}*   Budget{cost_quota = sim ticks, poll_quota, wall deadline = envelope}
│       ├── PlantStepRegion   CapSet<1,0,0,0,0>  Cx-free kernels via Checkpoint; scoped_cpu tiles; times/seeds are inputs
│       ├── AgentSessionRegion{agent}  obs/action session channels; two-phase action permits
│       └── ScoringRegion     CapSet<0,0,0,0,0>  holds SealKey; emits ScoreCard + evidence-ledger rows
├── SolverRegion          CapSet<1,0,0,0,0>  LP/MILP/QP jobs; cancel → masked finalize → (incumbent, bound, certificate)
├── WorkerBridgeRegion    CapSet<0,1,0,1,0>  spawns refining's own fsim worker (subprocess, own FrankenSim pin)
├── FinanceBridgeRegion   CapSet<0,1,0,1,0>  spawns `fa`/`fad` (asupersync 0.5.0 universe → subprocess only)
└── OperationsRegion      CapSet<1,1,0,1,0>  CLI socket, doctor/repair, TUI feed; MCP is a SEPARATE fastmcp process
```

- **The single `Cx` constructor** is `frefine-runtime`. Only `-runtime`, `-ledger`, `-gym`, `-cli` and the worker client may name `asupersync::Cx`. This mirrors chemistry INV-SUB-04 (`franken_chemistry/planning/brenner/analyses/R1_unified_crate_map_and_schema.md:138`, mtime 17:12).
- **Domain obligations**, layered over asupersync `Ack`/`Lease`/`Transaction`:
  - `OB-ACTION`: an action is reserved, then applied or refused with a code;
  - `OB-EPISODE`: an episode is opened, then closed with a scorecard or marked `invalid`;
  - `OB-SEAL`: a prediction is sealed before the truth that scores it resolves;
  - `OB-POST`: an FA posting has its `EntryRef` recorded or is refused (mining OB-POST);
  - `OB-NOMINATION`: a carrier nomination is allocated or rejected (§9).
- **Budgets.** Use `cost_quota` in simulated ticks and solver iterations as the *fairness* budget, because it is identical on every host. Wall deadlines (`tightened_by_timeout`) are only the safety envelope. If the owner applies chemistry's RULE 1.1 suite-wide (≤16 GiB, ≤8 cores, ≤3,600 s per run, retries charged cumulatively; `PLAN_SPINE.md:156-157`), it becomes the outer envelope.
- **Lab test matrix:** episode lifecycle; agent disconnect and reconnect; cancel during an LP solve; crash at every reserve, commit or publish boundary; multi-agent noninterference. Run seeds 0..999 in CI with DPOR, and use only the 12 fed oracles as evidence.

---

## 3. Part A2: the asupersync version universes (cross-cutting)

FACT, from each repo's `Cargo.lock` or `Cargo.toml` at the HEAD in §1:

| Universe | Repos |
|---|---|
| **0.7.0** | asupersync 0.7.0; fsqlite **HEAD** (workspace `Cargo.toml:216`, bumped 2026-11-27 by `2fd94f0f7`, not yet released); ftui 0.11.0/0.11.1 (`crates/ftui-runtime/Cargo.toml:82`); frankenfs (`Cargo.toml:132`); fnp (`=0.7.0`, `default-features=false`, `Cargo.toml:50`); ft (`Cargo.toml:53`); fp (optional, `fp-runtime/Cargo.toml:20`); fnx (optional `>=0.3.4,<0.8`, `fnx-runtime/Cargo.toml:19`); fsci (only `fsci-conformance`, `Cargo.toml:55`); franken_robotics (`Cargo.lock:99-100`) |
| **0.6.2** | fastmcp 0.14.0 (`=0.6.2`, `fastmcp_rust/Cargo.toml:42-44`: "a Cx from one asupersync version is not a Cx of another"); frankensearch 0.8.0 (`Cargo.toml:72`); frankenterm; **released** fsqlite 0.5.1 (`CHANGELOG.md:26`) |
| **0.6.0** (git rev `3d0151ae`) | fgdb (`crates/fgdb/Cargo.toml:12`) |
| **0.5.0** | FA (git rev `78b64636`, `Cargo.toml:64`); frankengit (`Cargo.toml:29`); mcp_agent_mail_rust 0.3.41 (patched to rev `2946438a`); FSS (`Cargo.lock:53-55`, five crates); fj (only `fj-conformance`); mining (metadata only) |
| **path `../asupersync`** | frankensim (`Cargo.toml:201`). Its lock carries both 0.6.2 (through fsqlite 0.5.1) and 0.7.0. Toolchain `nightly-2026-07-06`. |

- FACT: chemistry's spine adopts "One asupersync package id per workspace (0.7.0), proven on every CI run" (`franken_chemistry/planning/PLAN_SPINE.md:158-159`).
- FACT: chemistry classifies fastmcp_rust `=0.6.2`, frankensearch 0.6.2, fgdb `=0.6.0` and `fj-runtime 0.5.0` as "blocked/subprocess-only". Its upstream ask UA-19 asks them to move to 0.7.0 (`B1:301`; `R1:467`).

INFERENCE, recommended pin set for refining:
- **Main graph (0.7.0):** asupersync `=0.7.0` with `[patch.crates-io]`; fsqlite at an exact git rev on 0.7.0 until the next release; ftui `=0.11.1` on the asupersync lane; fnx without `asupersync-integration`; fsci with default features off; fp with default features off (to avoid C `rusqlite` and keep only the time-series crates); fnp RNG; ft only if learned surrogates are in scope.
- **Separate processes:** `frefine-mcp`, a fastmcp 0.14 binary on 0.6.2 talking to `frefined` over a local socket, linking no gym core (chemistry ADR-008 / `R1:22`, `:27`, `:100`); `fa`/`fad` (0.5.0); fgdb, if used at all; frankensearch, if retrieval is wanted before it moves.
- **Gate:** a CI check that `cargo metadata` shows exactly one package id each for `asupersync`, `fnx-classes` and `fsqlite` (mining L-5, §27.5).
- **Co-file:** chemistry's UA-19.

---

## 4. Part A3: storage, search, surfaces, accounting, FrankenSim

### 4.1 frankensqlite (fsqlite 0.5.1): the persistence substrate

- FACT, history:
  - v0.5.1 released 2026-11-21 (tag `545c4ebfd`); v0.4.13 on 2026-11-01; 1,414 commits since 2026-10-28.
  - 0.5.0 (2026-11-12) was "breaking: `Cx` appears in public APIs". Its four known issues are now closed in `.beads` (`frankensqlite/CHANGELOG.md:27`).
  - 0.5.1 adds page encryption (`PRAGMA key`/`rekey`), automatic WAL-FEC (RaptorQ) self-healing on open, a `PRAGMA threads` parallel scan, `immutable=1` opens, `fsqlite::blocking::block_on`, `Transaction::begin_deferred`, a v5 WAL commit certificate (XXH3-128), and crash and lock fixes. "Zero `tokio` in `Cargo.lock`" (`CHANGELOG.md:66-110`).
  - Earlier data-integrity advisories (0.4.10 b-tree corruption, 0.4.12 DESC-index join) are recorded in the CHANGELOG (`:29-31`).
- FACT, limits still true:
  - "Compatibility mode over standard SQLite files is the live runtime path"; native/ECS mode is "design plus partial implementation" (`README.md:29`, `:206`).
  - The merge ladder is dormant; same-page drift aborts with `SQLITE_BUSY_SNAPSHOT` (`:208-216`).
  - `FOR SYSTEM_TIME AS OF` works for `:memory:` databases only (`:1779`).
  - Some CTE, view, JOIN, GROUP BY and window shapes fall back to connection-level execution (`:198-201`).
  - FTS5, JSON1 and R-tree are live; FTS3/4 are not (`:205`).
- FACT, APIs:
  - `Connection::open(..).await`, `execute`, `execute_with_params`, `prepare`/`query_with_params`, `SqliteValue`, `FrankenError::is_transient()`;
  - `ConnectionEnv::new_with_root_cx`;
  - `compat::TransactionExt`, where dropping a transaction "records a mandatory rollback obligation";
  - `Connection` is `!Send + !Sync`, so use one connection per worker or `spawn_local`;
  - plain `BEGIN` promotes to `BEGIN CONCURRENT`, and page-level SSI is on by default (`README.md:101`, `:884-885`, `:1399-1526`).
- INFERENCE, role: the queryable projection for runs, seeds, scenario catalog, step summaries, scorecards and leaderboards; FTS5 over procedures; R-tree over plot plans and tank farms.
  - Episode **replay authority** must be the gym's own append-only, hash-chained log (mining L1 pattern), not `FOR SYSTEM_TIME`.
  - Use asupersync's new `with_sqlite_transaction_with_state` only on the AS `sqlite` lane. That lane is C SQLite, so do not use it.

### 4.2 frankengraphdb (fgdb 0.0.1): optional projection only

- FACT: unreleased, with "no tagged releases, supported installer … or compatibility promise" (`IMPLEMENTATION_STATUS.md:9`). 110 capability sections say "qualification pending".
- FACT: durable symbol catalogs are new but pending (`:2477-2490`).
- FACT: `fgdbd` serves FGP, a Bolt 5.0 subset and HTTP JSON. Subscriptions are in-process only (`:4564-4581`).
- FACT: the remaining systems include full SSI, full ISO GQL, the optimizer and spill (`:4825-4838`). `Point` is not indexable for 1.0 (`COMPREHENSIVE_PLAN…:157`). It is on asupersync 0.6.0.
- INFERENCE: flowsheet and pipeline topology fit a graph semantically, but follow mining KILL-2: fgdb is an optional projection behind a measured-benefit gate. The default is in-memory fnx graphs persisted as fsqlite rows.

### 4.3 frankensearch 0.8.0

- FACT: `IndexBuilder`, `TwoTierIndex::open`, `TwoTierSearcher::new(index, fast_embedder, TwoTierConfig)` and `EmbedderStack` (`frankensearch/src/lib.rs:32-119`). `frankensearch::Cx` re-exports asupersync's (`:280`).
- FACT: a pure-Rust, ONNX-free quality tier is new: `--no-default-features --features semantic-native` provides Model2Vec, native MiniLM and native reranking (`README.md:176-196`). The default build still uses ONNX.
- FACT: it is on asupersync 0.6.2.
- INFERENCE: use it for retrieval over operating procedures, P&ID and HAZOP text, MOC and incident history, assay libraries and regulations, as agent tools. Admit only the `quill` plus `semantic-native` features. Run it out of process until it moves to 0.7.0.

### 4.4 frankentui (ftui 0.11.1)

- FACT: an Elm-style `Model{update, view}` driven by `App::new(..).screen_mode(ScreenMode::Inline{ui_height}).run()`. Runtime lanes are `Legacy`, `Structured` (the default) and `Asupersync` (`asupersync-executor` feature). It emits evidence JSONL and has 70 widgets (`README.md:170-225`, `:416`, `:753-768`).
- FACT: on asupersync 0.7.0 since v0.11.0 (`CHANGELOG.md:21-22`).
- INFERENCE: an inline-mode episode console (unit KPIs, constraint margins, alarm floods, agent-action ticker), confined to one `*-tui` crate with no authority path.

### 4.5 fastmcp_rust 0.14.0: the agent surface

- FACT, API:
  - `#[tool]`, `#[resource(uri=..)]` and `#[prompt]`, each an `async fn f(ctx: &McpContext, ..) -> McpResult<T>`;
  - `auto::ServerBuilder::new(name, ver)…run_stdio_with_cx(&cx)`; `modern` pins protocol 2026-07-28;
  - `run_http*`; WebSocket behind `websocket-experimental`;
  - new in 0.14: enterprise authorization, MCP Apps, and async Task control (`ServerBuilder::final_tasks`, `task_supervisor`) (`README.md:535-646`; `CHANGELOG.md:9-24`).
- FACT, conformance: server-mode official conformance is 112 SUCCESS / 0 FAILURE / 2 WARNING / 1 INFO out of 115 checks (`README.md:39-53`). "MCP 2026-07-28 support is under implementation and remains unverified" (`:22-26`).
- FACT, pins and backlog: asupersync `=0.6.2`; toolchain `nightly-2026-08-25`; 736 open beads.
- INFERENCE: build `frefine-mcp` as a thin projection of one verb registry: observation and action verbs, `prepare_*` → `step`, tool clusters of at most 7, typed refusals, and CLI = MCP = TUI parity (mining §30.3, PO-ADIT-2; chemistry INV-GYM-11). Long episode runs map onto the fastmcp Task API.

### 4.6 franken_accounting (FA 0.0.1)

- FACT: "Verified at 46e48c36102d (2026-11-23): RED" and "implementation in progress" (`README.md:16`, `:26`).
- FACT: the live surfaces are posting and reversal, trial balances with certificates, `fa query` GQL, `fa close`, and `fa-mcp --token` (`:27`).
- FACT: it is on asupersync rev `78b64636` (0.5.0) with fgdb rev `1f854205` and fastmcp 0.12 (`Cargo.toml:64-85`). It has **no fsqlite**; its storage is fgdb.
- INFERENCE: mining's rule, "subprocess, never a crate" (§27.2), is even more binding for a 0.7.0 refinery. The company layer emits FA intents through `fa --json`/`fad` and imports certificates. R-track R-accounting should own the details.

### 4.7 frankensim (brief; R1 covers it in depth)

- FACT: 195 `fs-*` crates. Toolchain `nightly-2026-07-06`. A mutable path dependency on `../asupersync`, and `fs-ledger` reaches fsqlite through out-of-repo paths (`crates/fs-ledger/Cargo.toml:19-23`). Beads: 1,157 open and 1,186 deferred.
- FACT: there is no gym substrate. Per robotics: "FrankenSim does not contain what a gym needs. No batched environments … no MCP server" (`franken_robotics/COMPREHENSIVE_PLAN…:648`).
- FACT: there is no "Airlock" crate; that is chemistry's own term for its worker boundary.
- FACT, process-relevant crates: `fs-thermochem`, `fs-gas` (finite-rate reactors), `fs-porous` (reactive porous media with stiff kinetics), `fs-multiphase` (a stirred vessel component), `fs-time`, `fs-solver` (Newton–Krylov, continuation), `fs-opt` (an IR only), `fs-system` (Components, Connections and stream ledgers), `fs-scenario` (seeded ensembles), `fs-exec` (a two-lane executor on asupersync).
- INFERENCE: lift-only, or a refining-owned worker process (§8.3). Never take a path dependency on it.

### 4.8 Low relevance

- **frankenredis 0.3.0.** FACT: claims parity on all 241 Redis 7.2 base commands, and has no asupersync dependency. INFERENCE: no role; use asupersync channels instead.
- **frankenfs.** FACT: "All profiles remain experimental". INFERENCE: pattern only (staged → visible → durable publication).
- **frankengit.** FACT: pre-release, on asupersync 0.5.0. INFERENCE: the `constellation.lock` pattern only.
- **frankenterm 0.15.21.** INFERENCE: development tooling only.

---

## 5. Part A4: numerics for a refinery

### 5.1 Optimization: LP, MILP, QP and NLP (critical)

**frankenscipy `fsci-opt` (0.5.1 @ f2545c6b0).**

- `linprog(c, a_ub: &[Vec<f64>], b_ub, a_eq: &[Vec<f64>], b_eq, bounds, LinprogOptions)` (`crates/fsci-opt/src/linprog.rs:208`). FACT, spot-checked.
  - It returns SciPy and HiGHS's result shape, "from two solvers written here (HiGHS is not linked)" (`:1-6`).
  - `LinprogMethod::{Highs, HighsDs, HighsIpm}` (`:86-98`).
  - Highs and HighsDs run a **bounded primal revised simplex** on a dense LU basis with product-form updates, refactorized every 50 updates. It uses Dantzig pricing, a Harris ratio test and Bland's rule against cycling (`:8-18`, `:47`).
  - HighsIpm runs Mehrotra predictor–corrector, then a crossover to a basis.
  - Rows and columns are equilibrated by powers of two (`:35-37`). "there is no presolve" (`:39`).
  - It returns basis duals and marginals.
- `milp(MilpProblem{c, integrality, a_ub, b_ub, a_eq, b_eq, bounds}, MilpOptions{max_nodes, lp_maxiter, mip_rel_gap, mip_abs_gap})` (`lib.rs:1423-1446`, `:1686`). FACT.
  - `Integrality::{Continuous, Integer, Binary, SemiContinuous, SemiInteger}` (`:1382-1390`).
  - Best-bound search on a `BinaryHeap` (`:1470-1479`). Default `max_nodes` is 2,048 (`:1798`). Reports `mip_dual_bound` and `mip_gap`.
  - INFERENCE: the sub-reader's grep found no cuts, presolve or primal heuristics.
- Tests (FACT): differential tests against SciPy (`diff_opt_milp.rs`, `diff_opt_linprog.rs`, `diff_opt_linprog_highs.rs`), plus 204 tests in `lib.rs` and 26 in `linprog.rs`.
- Doc drift (FACT): `README.md:435` still says "No presolve, no scaling, no sparse input" and "Depth-first branch-and-bound". The source has scaling and best-bound search. Report this upstream.
- NLP (FACT):
  - `minimize` offers Nelder-Mead, BFGS, CG, Powell, L-BFGS-B, Newton-CG, TNC, SLSQP (Kraft TOMS 733), the trust-region family, trust-constr (Byrd–Omojokun SQP or trust-region IPM, **dense Jacobians only**) and COBYLA (`minimize.rs:140`; `README.md:99`, `:432`).
  - Global heuristics: `differential_evolution`, `basinhopping`, `dual_annealing`, `shgo`.
  - Also `nnls`, `lsq_linear` and `linear_sum_assignment`.
- Least squares (FACT): `least_squares` accepts analytic CSR Jacobians and grouped sparse finite differences through LSMR (`README.md:99`). This closes R8's open question on Jacobian sparsity.
- QP (FACT): **there is none.** No quadprog or QP entry point exists.

**franken_mining `fmine-lp` (@ 1d9159a9).**
- FACT: a restarted PDHG (PDLP) with Ruiz and Pock–Chambolle scaling, adaptive steps, restarts, **certified dual bounds** by dual repair and outward rounding, and Farkas-ray infeasibility certificates (`crates/fmine-lp/src/pdlp.rs:1-33`).
- FACT: `solve(&LpProblem, &PdlpOptions)` (`:297`); free-format MPS `read`/`write`/`read_values` (`mps.rs:404`, `:569`, `:667`).
- FACT: "MILP, QP and decomposition are later slices" (`lib.rs:8`). 37 tests. Class DeterministicPerIsa.
- FACT: `fmine-optimize` is not an LP. It is Hochbaum pseudoflow for maximum-weight closure on an `i64` CSR graph with a verifiable certificate, a TopoSort heuristic scheduler, and exact cutoff grades (`fmine-optimize/src/lib.rs:1-15`). INFERENCE: the pseudoflow-plus-certificate pattern is reusable for any exact-integer closure problem.

**Elsewhere in the suite.**
- FACT, frankensim: `fs-opt` is an optimization-problem IR only. `fs-ascent` has L-BFGS, augmented Lagrangian with KKT certificates, and log barrier. `fs-sos` has a block-SDP IPM. `fs-truss` has a truss-specific PDHG `LayoutLp` (`src/lp.rs:972`).
- FACT, fnx: `network_simplex_int` is an exact-integer primal network simplex (i64 data, i128 intermediates, explicit overflow status, deterministic pivoting) (`fnx-algorithms/src/network_simplex_int.rs:1-20`, `:799`; spot-checked).
- FACT, a third-party solver already in a suite lockfile: frankenmermaid's `fm-layout` uses `good_lp` 1.15.3 with the pure-Rust `microlp` 0.6.0 backend by default. HiGHS is opt-in ("builds a C++ solver") (`frankenmermaid/crates/fm-layout/Cargo.toml:16-18`, `:44`; `Cargo.lock`). INFERENCE: this is a non-suite, crates.io dependency used for diagram layout, so it is not an admissible planning engine. It shows only that the suite has so far reached for a third-party crate rather than build a MILP.

**Conclusion (INFERENCE).**
- Today the suite can solve a unit-level or small blending LP or MILP exactly: dense, up to roughly a few thousand rows, through fsci.
- It can solve a *relaxation* of a large sparse LP approximately but with certified bounds, through fmine-lp PDLP.
- It **cannot** do any of the following:
  - solve a PIMS/Aspen-class refinery planning model (10³–10⁵ rows, sparse, warm-started, with presolve);
  - run successive LP or distributive recursion for pooling and blend-property nonlinearity (octane, RVP and viscosity blend indices);
  - run MILP scheduling (crude unloading, tank-to-CDU sequencing, blend-header campaigns) with cuts and heuristics;
  - solve QPs for MPC or APC.
- These form the largest numerics build for refining, and the owner should ask whether it becomes a shared suite crate, since chemistry and pipelines would also benefit. A minimal credible path:
  1. A sparse bounded **dual** simplex with presolve, warm start, and dual and Farkas certificates, verified against fsci `linprog` and fmine-lp PDLP as oracles.
  2. SLP with distributive recursion on top of it.
  3. Best-bound B&B with simple cuts (Gomory, cover) and a diving heuristic, verified against fsci `milp` on small instances.
  4. An active-set or ADMM QP for controllers.
  5. PDLP kept as the warm-start and relaxation path for very large models.
  6. An exact-rational re-verification of the final basis for any score that feeds a leaderboard, so that agent rankings never depend on solver tolerance noise.

### 5.2 Sparse linear algebra

- FACT, fsci-sparse:
  - `CsrMatrix` with `usize` indices (`formats.rs:601-606`);
  - direct solvers `spsolve`, `splu`, `factorized` and `spilu`, with orderings COLAMD, Natural, MMD AᵀA, MMD Aᵀ+A, RCM and AMD (`linalg.rs:62-70`, `:5936-6600`);
  - Krylov solvers `cg`, **`cg_preconditioned`** and **`pcg` (ILU)** (new since R8), `gmres`, `gmres_preconditioned`, `bicgstab`, `bicgstab_preconditioned`, `minres`, `eigsh`, `lobpcg`;
  - **no sparse Cholesky or LDLᵀ and no AMG**;
  - 19 `std::thread::scope`/`spawn` sites, so thread-count dependence of reductions is still OPEN (mining OPEN-SUITE-5).
- FACT, frankensim `fs-sparse`: supernodal multifrontal LDLᵀ with inertia, which mining lifted with provenance headers (`fmine-numerics/src/sparse.rs:1`, `direct.rs:1-30`), and smoothed-aggregation AMG `SaAmg` (`fs-sparse/src/precond.rs:538`).
- INFERENCE: refining needs a sparse LU with Markowitz pivoting and update for the simplex basis. fsci `splu` can be the oracle, but a basis-update-capable LU must be built. LDLᵀ with inertia (lifted) serves IPM and NLP KKT systems.

### 5.3 ODE and DAE integration (reactor kinetics, dynamics)

- FACT, fsci-integrate:
  - `SolverKind::{Rk23, Rk45, Dop853, Radau, Bdf, Lsoda}` (`api.rs:66-75`, spot-checked).
  - `SolveIvpOptions` has `t_eval`, `dense_output`, `events`, rtol and atol, `max_step`, `jac` (dense), **`jac_sparse`** (an analytic CSC Jacobian for BDF and Radau, keeping sparse Newton factors), `jac_sparsity` (grouped finite differences), and `lband`/`uband` for LSODA (`:214-253`).
  - Entry points: `solve_ivp`, `solve_ivp_with_audit`, `solve_ivp_with_casp_portfolio`, `solve_ivp_many` (a parallel ensemble over initial-state rows), and stepwise `BdfSolver::new_with_jacobian` / `Radau::new_with_jacobian` behind `OdeSolver::step()` (`bdf.rs:725`, `radau.rs:581`, `solver.rs:33-39`).
  - BDF and Radau match SciPy "step for step". LSODA is "bit-identical to SciPy 1.17.1" (`README.md:424-426`). That README row also says banded Jacobians are absent, which contradicts `api.rs:244-252` and a test at `:4355`; the README is stale.
  - `solve_bvp` exists. 501 tests in `fsci-integrate/src`.
- FACT, limits:
  - `EventFn = fn(f64,&[f64]) -> f64`, `JacFn` and `SparseJacFn` are **plain function pointers**; the right-hand side is a `FnMut` closure (`api.rs:20`; `lsoda.rs:62`; `bdf.rs:35`).
  - **No mass matrix or DAE support.** `is_algebraic_dae` only biases solver selection (`fsci-runtime/src/lib.rs:2015-2060`).
  - No forward or adjoint sensitivities.
- FACT, frankensim:
  - `fs-gas::chemistry` integrates 0-D reactors by damped backward Euler or SDIRK2 with step doubling and analytic Jacobians, in adiabatic or isobaric mode (`fs-gas/src/chemistry.rs:1-17`, `:59-71`).
  - `fs-porous` uses ROS2 Rosenbrock subcycling.
  - `fs-time` provides IMEX (linear stiff part), exponential, generalized-α and symplectic integrators.
  - DAE causalization "deliberately implements none of those algorithms" (`fs-ir/src/machine/causalization.rs:1-9`). `fs-phs` defers DAEs.
- INFERENCE:
  - Steady-state and dynamic kinetic reactor models (FCC riser, hydrotreaters and hydrocrackers, reformers, alkylation, coker drums) can be built today on fsci BDF or Radau with `jac_sparse`. Use the stepwise API so each gym tick runs under a `Checkpoint` and budget.
  - Wrap the `fn`-pointer events and Jacobians: generated monomorphized shims, or an upstream ask for closure types.
  - **Dynamic columns, drums with level control and heat-exchanger networks are DAEs.** Refining must build an index-1 semi-explicit DAE integrator (Radau IIA with a mass matrix, extending fsci's `radau.rs`) or commission it upstream. Until then, dynamic models must be reduced to ODEs (stiff pseudo-dynamic relaxation of algebraic constraints), which the gym must label as a lower-fidelity rung.

### 5.4 Nonlinear equations and thermodynamics

- FACT, fsci-opt root finding:
  - systems: `fsolve`, `root`, `root_many`, `broyden1/2`, `anderson`, `newton_krylov` (with options), `df_sane`, `lm_root`;
  - scalar: `brentq`, `toms748`, `ridder`, `halley`;
  - `nonlin_solve` (`root.rs:121-3202`; `nonlin.rs:1135`).
- FACT, fsym: `compile_residual_system` gives checked sparse Jacobians and JVP/VJP products. The sparse root backend handles up to 256 variables (`README.md:408-423`, `:592-616`). It still has path dependencies on `../franken_numpy-pin` and `../frankenscipy-pin` (`Cargo.toml:96-99`).
- INFERENCE: flash and tear-stream convergence and equation-oriented unit models use fsci root solvers at runtime. Use fsym at **design time** to derive analytic sparse Jacobians for kinetics and unit models, and emit golden formulas.
- FACT, thermodynamics in frankensim `fs-thermochem` (CONTRACT.md, 4,636 lines):
  - Peng–Robinson for up to 64 components with caller-supplied Tc, Pc, ω and binary-interaction matrix. "No critical property, interaction coefficient or phase identity is inferred from a species name" (`:3770-3790`).
  - Tangent-plane stability and `two_phase_flash_pt` (Rachford–Rice, fugacity equality, no third-phase proof) (`:3740-3767`). "A global multicomponent flash certificate remain[s] outside its claim" (`:4554`).
  - NASA-9, Gibbs minimization, `src/solution/nrtl.rs` and `uniquac.rs`.
  - Kinetics op-tree v2 (third-body, Lindemann and Troe). "supplies no time integrator" (`:2976`).
  - There are **no** SRK sources and no pseudo-component, petroleum or assay content (a grep of the CONTRACT for `pseudo.?component|petroleum|assay|crude|lumped` returns nothing).
  - Chemistry reads it as: up to 512 elementary reactions, every species must be in the NASA-9 bank, no fractional-order global reactions (`franken_chemistry/planning/brenner/distillations/disagreement_register.md:279-292`).
- INFERENCE: refining owns petroleum characterisation: assay → TBP → pseudo-cuts → Tc/Pc/ω and BIPs (Riazi–Daubert, Twu, Lee–Kesler), Grayson–Streed and Chao–Seader K-values, free-water three-phase flash, IF97 steam, petroleum viscosity and blending indices, and lumped or LHHW kinetics. Pseudo-components then feed fs-thermochem's PR as caller-supplied constants. That works only because PR "infers nothing from names", which makes a clean seam (§8).

### 5.5 Statistics and Bayesian inference

- FACT, fsci-stats:
  - 109 continuous and 18 discrete distributions;
  - `linregress`, `bootstrap`, `permutation_test`, `fit_mle`, and **`fit_mle_censored`** (new; `mle.rs:2889`);
  - QMC samplers (Sobol, Halton, LHS);
  - no MCMC and no Kalman filter.
- FACT: mining `fmine-infer` has NUTS (`sample_nuts`, `nuts.rs:114`) with dual averaging and windowed mass adaptation, plus split-R̂, ESS and E-BFMI certificates, and a BitwisePortable reverse-mode tape (`lib.rs:1-16`).
- FACT: mining `fmine-numerics` has `reconcile_linear` (weighted least squares with covariance; `MAX_OBSERVATIONS = 128`, `MAX_CONSTRAINTS = 64`) and `reconcile_nonlinear` (Gauss–Newton or SQP) (`reconciliation.rs:28-29`, `:294`; `nonlinear.rs:80`).
- FACT: frankensim `fs-assimilate` provides linear-Gaussian assimilation.
- INFERENCE: refinery **data reconciliation** (mass and yield balance, meter bias, gross-error detection) is a first-class need. Lift mining's reconciliation with provenance and raise its caps (a refinery has 10³–10⁴ tags). Lift NUTS for kinetic-parameter and catalyst-deactivation posteriors. Censored MLE suits run-length and equipment-failure data (turnaround intervals).

### 5.6 Graph algorithms (flowsheets, pipeline networks)

- FACT, fnx:
  - `network_simplex_int` (exact, deterministic);
  - `min_cost_flow` (successive shortest paths over string-keyed graphs, returning a `HashMap`, so sort its output);
  - `max_flow_edmonds_karp`, `preflow_push`, min-cut;
  - `dijkstra*`, `bellman_ford*`, `topological_sort`, `strongly_connected_components`, `simple_cycles`, `cycle_basis` (`fnx-algorithms/src/lib.rs:9789`, `:46574`).
- FACT, fsci-sparse: `shortest_path`, `dijkstra`, `bellman_ford`, `johnson`, `minimum_spanning_tree`, and `maximum_flow` with **int32 capacities**.
- INFERENCE:
  - Use `strongly_connected_components` and `simple_cycles` to pick tear streams in sequential-modular flowsheet convergence.
  - Use `network_simplex_int` on integer barrels per day for crude and product logistics (pipeline, rail, terminal) and the tank-to-tank transfer graph.
  - Do not use fsci `maximum_flow` above int32 bbl.

### 5.7 Autodiff

- FACT, fj 0.1.0: stale since 2026-10-26.
  - 162 primitives with VJP and JVP; `grad`, `custom_vjp`, `jacfwd`, `jacrev`, `hessian`, `jvp`, `vjp`, `linearize` (`fj-api/src/transforms.rs:345-582`).
  - "jit" means staging and caching over the CPU backend.
  - The GPU backend is "CPU-emulated" (`README.md:213`, `:447-452`).
- FACT, ft: `ft-autograd`; optimizers SGD, Adam, AdamW, RMSprop and LBFGS; modules Linear, Conv1d, LSTM, GRU and Transformer; Metal kernel crate; "CPU-first vertical slice" (`README.md:34-38`).
- FACT: mining did not depend on fj. It built its own tape and *verified* it against pinned fj fixtures.
- INFERENCE: copy mining. Use forward duals or a small reverse tape for flowsheet and kinetics sensitivities, with fj as a gradient *oracle* in tests. Use ft only for learned soft sensors, surrogates and baseline RL policies.

### 5.8 Dataframes and time series

- FACT, fp 0.7.1:
  - `rolling`, time-offset windows (`rolling_offset`, `_closed`, `_centered`), `ewm`, `resample(freq)`, grouped rolling and ewm, `merge_asof`, `date_range`, `tz_localize`, `asfreq` (`fp-frame/src/lib.rs:36094-36335`; `fp-join/src/lib.rs:11974`);
  - "1,387 packets replayed against the pinned pandas 2.2.3 oracle" (`README.md:41`);
  - arrow and parquet 60.2.0;
  - `rusqlite` with bundled **C SQLite** on by default (`fp-io` default `sql-sqlite`);
  - no decimal dtype.
- FACT, fnp 0.6.0: `Pcg64DxsmRng`, `PhiloxRng`, `SeedSequence`, `default_rng`, `.npy`/`.npz` and `memmap`. `UFuncArray` stores `Vec<f64>`.
- INFERENCE: fp fits historian- and DCS-style tag series (resampling, rolling KPIs, as-of joins of lab results to process data) with `default-features = false`. Money and inventory must never be `f64`; they need exact quantities (mining `ExactQty` pattern). fnp provides bit-exact seeded RNG streams.

### 5.9 Other repos

- **franken_lean.** FACT: "can independently audit a bounded set of real Lean artifacts … The R4 drop-in toolchain is still out of reach" (`IMPLEMENTATION_STATUS.md`, 2026-11-22). INFERENCE: optional proofs of small invariants, such as mass-balance identities and blend-index monotonicity.
- **franken_engine.** FACT: a JS/TS extension runtime, "research-grade infrastructure, not a packaged product" (`README.md:34-38`). INFERENCE: only for sandboxing user-written policy scripts in an arena.
- **franken_nlp.** FACT: one 3B model with candidate-quality results and pending gates (`README.md:70-79`). INFERENCE: not a dependency.
- **frankenmermaid 0.6.1.** FACT: 32 diagram types, including flowchart, sankey, gantt and state, with CLI and WASM SVG output (`README.md:33-58`). INFERENCE: process-flow diagrams, yield Sankeys and turnaround Gantt charts in reports, using default features only (no HiGHS).
- **franken_markdown 0.9.0.** FACT: HTML, PDF and EPUB output (`README.md:13`, `:24-33`). INFERENCE: episode and scorecard rendering.
- **franken_manim 0.5.0.** Note only: explainer-video rendering, not needed.

### 5.10 Capability matrix

Key: **I** = implemented and tested · **P** = partial or limited · **S** = schema only · **—** = absent. FACT per §5.1-5.9.

| Capability | fsci | fmine | frankensim | fnx | fj / ft | fsym | fp / fnp |
|---|---|---|---|---|---|---|---|
| Dense LP | **I** (primal simplex + IPM, no presolve) | — | — | — | — | — | — |
| Large sparse LP | — | **I** (PDLP, approximate, certified bound, MPS) | P (truss only) | — | — | — | — |
| MILP | **P** (dense B&B, ≤2,048 nodes default, no cuts) | — | — | — | — | — | — |
| QP | — | — | P (SDP IPM, augmented Lagrangian, barrier) | — | — | — | — |
| Local NLP | **I** (SLSQP, trust-constr dense, COBYLA, L-BFGS-B) | P (reconciliation SQP) | I (augmented Lagrangian, barrier) | — | ft LBFGS | — | — |
| Network and min-cost flow | P (max-flow, int32) | — | — | **I** (exact network simplex) | — | — | — |
| Sparse direct solve | I (LU; no Cholesky) | I (LDLᵀ, lifted) | I (LDLᵀ, AMG) | — | — | — | — |
| Krylov solvers and preconditioners | **I** | I | I (FGMRES, AMG) | — | — | — | — |
| Nonlinear systems | **I** | — | I (Newton–Krylov, continuation) | — | — | P (≤256 variables) | — |
| Stiff ODE | **I** (BDF, Radau, LSODA, sparse Jacobians, events, stepwise) | — | P (BE/SDIRK2, ROS2, IMEX) | — | — | — | — |
| DAE | — | — | S | — | — | — | — |
| Sensitivities and adjoints | — | — | P | — | fj (oracle) | P (symbolic) | — |
| Distributions and MLE | **I** (with censored) | — | — | — | — | — | — |
| MCMC | — | **I** (NUTS) | — | — | — | — | — |
| Data reconciliation | — | **I** (small caps) | — | — | — | — | — |
| EOS, flash, Gibbs | — | — | **I** (PR, NASA-9, NRTL, UNIQUAC) | — | — | — | — |
| Petroleum characterisation | — | — | — | — | — | — | — |
| Time series | — | — | — | — | — | — | **I** (fp) |
| Seeded RNG | I (QMC) | I (Philox) | I | — | fj ThreeFry | — | **I** (fnp) |

### 5.11 Determinism vocabulary

FACT: there are three incompatible vocabularies in the suite:
- mining: `Exact`, `BitwisePortable`, `DeterministicPerIsa`, `ThreadVariant` (`mining plan:6615-6624`);
- chemistry: C0 exact, C1 bit-identical on the same ISA at any thread count, C2 fixed schedule, C3 statistical, C4 uncontrolled (`B3_gym.md:514-524`);
- robotics: D-classes, where "class D4" is nondeterministic training (ADR-CORTEX-09, `robotics plan:12404`).

INFERENCE: adopt chemistry's C0–C4. It is the sibling that is planning concurrently, and its C1/C2 split says what thread-count independence means. Publish a mapping table to mining's names. Every gym score records its class. A **leaderboard requires C0 for money, inventory and conservation, and at least C1 for plant trajectories**. Paired comparisons are refused under C3 or C4.

---

## 6. Part A5: the suite "gym" pattern

### 6.1 State: specified in four places, implemented in none

- FACT: no `franken_*` repo or frankensim has a gym, arena, episode or env crate. The checked lists contain only unrelated benches (`fa-bench`, `fln-bench`, `fln-env`, `fo-bench`) and frankensim's `fs-benchmark` and `fs-scenario`.
- FACT: robotics' README answers "Is there a studio implementation? **Not yet.** The studio, gym and agent interfaces are proposals" (`franken_robotics/README.md:68 @ 4ae4b6ee`). Its implemented crates are `frob-{cert, chronicle, cli, conformance, core, fsim, kernels, kir, lie, verbs}`.
- FACT: franken_agent_detection is a crate that detects installed coding agents and reads their sessions (`README.md:1-20 @ d42184d`). It is not an evaluation harness.
- FACT: the only working code is mining's `fmine-gen`, a "synthetic-truth world generator and sealed scoring harness" (`crates/fmine-gen/src/lib.rs:2`; `harness.rs:1-5`).

| Lineage | Unit of work | Where (FACT) | Status |
|---|---|---|---|
| Robotics Cortex + Arena | RL environment step over vectorized worlds; acceptance by requirement verdicts | robotics plan §23 (`:12370`), §24 (`:13280`), §39 (`:25741`) | Plan only |
| Chemistry Bench | campaign → study → **protocol run**; RL stepping demoted to an annex | `franken_chemistry/planning/brenner/analyses/B3_gym.md:12-31` (mtime 14:17); `PLAN_SPINE.md:62-65` | Plan only (being written today) |
| FSS agent qualification `QL-AGENT-001` | A mission through a 15-step operating loop, scored on held-out missions | `franken_surveillance_system/AGENT_OPERATING_MODEL.md:17-58`, `:1340-1391 @ 130144e84` | Holdout evaluator implemented |
| Mining sealed synthetic truth | A sealed world, with predictions scored after the fact | mining plan §33.3 (`:7207-7234`), §30.4 (`:6818-6834`); `fmine-gen` | **Implemented** |
| Distributor DecisionEpisode | situation → evidence cut → alternatives → prediction → action → outcome; promotion loop to policy | `franken_distributor/COMPREHENSIVE_PLAN…:8712-8740 @ 2f51052` | Plan |

### 6.2 Robotics: the most complete specification

All FACT, robotics plan @ 4ae4b6ee.

- **API.** `VecEnv::{reset(mask, seeds: &SeedPlan, cx), step(actions, cx), snapshot(worlds), restore(snapshot)}`. `StepView` carries `obs` (the final observation for an ended world), `reward` integrated over the control interval, `dt_sim`, separate `terminated`/`truncated`/`invalid` masks, `needs_reset`, `applied_action` (after the limiter or shield), and `info` (sample ages, validity masks) (`:12415`).
- **Rules E-1 to E-9** (`:12439-12462`):
  - explicit reset by default, and stepping an ended world is refused;
  - the final observation is preserved;
  - termination ≠ truncation;
  - invalid physics gets weight zero but is kept and counted;
  - actions are checked before any mutation;
  - typed spaces with unit, frame, validity and age;
  - per-world seeds;
  - observation access classes `actor`, `critic-only` and `evaluation-only`, with out-of-class reads refused;
  - a causality test.
- **Time** (`:12477-12490`): physical discounting γ(Δt) = exp(−β·Δt); a running reward is a rate integrated over simulated time; event terms count once per event identity.
- **Acceptance** (`:13310-13341`): ADR-ARENA-01 "Requirements decide acceptance; reward terms train". Normalized margins ρ = ψ/s. Explicit rational clocks. A study is anytime-valid or fixed-n, never both. Discovery and confirmation lanes are separate. Infeasible scenarios are kept and counted. A fixture is complete before its first run.
- **Scorecards** (`:13552-13596`): no single scalar unless the task defines one. Outcome columns are `satisfied`, `violated`, `undetermined`, `invalid`, `infeasible-for-candidate`, `infeasible-for-class` and `refused`. Two denominators. Removing a scenario changes the battery's identity.
- **Blinded qualification** (`:13871-13946`): commit → spend → draw → run → answer (receipt only) → close. α_i = α/[i(i+1)]. Fresh clusters drawn from a sealed key. The discovery lane never reads confirmation worlds. The motivating arithmetic is that 14 null submissions at 5% give a 51% false-promotion chance.
- **Exploitation detectors on finalists** (`:12870-12909`): halved time step, tier up, parameter shifts within card uncertainty, alternate laws, tolerance ÷10, and a work-energy audit. A rank flip marks the result `model-conditional`.
- **Leaderboard** (`:22194-22210`): per-agent namespaces; attenuable, budget-debited capability tokens; a read-only view over a grow-only, content-addressed archive; ties broken by (metric, content address).
- **Rival stacks** (`:12380`, `:25741`ff): an optional Gymnasium-compatible adapter, with the Rust `VecEnv` as the stepping authority (ADR-CORTEX-02).

### 6.3 Chemistry: evaluation without stepping

All FACT, `B3_gym.md`.

- The robotics step is "killed as the unit" because chemistry's decisions are "a one-step contextual bandit" with no carried physical state (`:17`, `:99`, `:103-108`). Stepping survives in `annex/fchem-gymnasium` behind KILL-RLPROC: RL must beat a scripted schedule plus Bayesian optimization by at least 10% (`:575-585`).
- `ProtocolCard` is data, with id = BLAKE3 of its canonical JSON (`:281-346`). `ObservationRecord` is shape-symmetric with real lab records (PO-GYM-05).
- There are four lanes, with α-spending (`:469-479`): discovery; virtual confirmation; at least 25% of calibration specimens sealed; physical confirmation through `predict.seal`.
- There are four budget currencies (compute, error, statistical α, lab tests) and a mandatory `estimate()` dry run.
- INV-GYM-01: "a verdict never reads a reward" (`:407-440`).
- The "Shadow Lab" is a sealed hidden-truth world whose model forms differ from the agent's (`IDEA_WIZARD_30_5_15.md:75`, ranked #14).

### 6.4 Mining: the only working code

- FACT: `ScoringHarness` exclusively holds a `SealKey`. `SealedTruth<T>` carries a `truth_commitment` (sha256 of the canonical truth bytes) and a redacting `Debug`. `ScoreCard` reports `empirical_coverage_80`, `relative_rmse` and bias. Submissions are typed `IntervalPrediction`s, validated before scoring (`fmine-gen/src/harness.rs:62-92`; `seal.rs:45-130`).
- FACT: `SealKey::mint` derives the key deterministically as blake3(`"FMINE-SEAL-V1:"` ‖ seed_root ‖ tag) (`seal.rs:55-63`).
  - INFERENCE: secrecy rests on type privacy plus an unpublished seed root. A public leaderboard needs the seed root held **server-side** and never derivable from scenario metadata.
- FACT: worlds come with a correctly specified control, misspecified variants and identifiability probes. A probe must yield a typed refusal, not a number (`mining plan:7207-7234`).
- FACT: agents are "first-class principals, not a back door". Agent uploads are quarantined as `AgentUpload`, and agents prepare effects but cannot mint `HumanAuthorityToken`s. GATE-ROBOT-01 requires a fresh agent with only `fmine robot-docs` to complete at least 18 of 20 scripted tasks with 0 authority writes (`:6818-6834`, `:6863`).

### 6.5 FSS: agent behaviour metrics

- FACT: one loop, "restore/resume → orient → prioritize → inspect → hypothesize → acquire discriminating evidence → compare/counterfactually simulate → plan → prepare → commit → watch/monitor → reconcile → resolve → learn → hand off or close", with every step "anchor-pinned, budgeted, capability-scoped, resumable, and evidence-bearing" (`AGENT_OPERATING_MODEL.md:17-58`).
- FACT: `QL-AGENT-001` measures mission correctness and expected loss, calibration and abstention, unsafe or duplicate effects, context tokens, round trips, compute, operator burden, idempotency under lost ACKs, pause and resume with no lost obligations, multi-agent noninterference, and accretive improvement on held-out missions (`:1340-1391`).
- FACT: `fss-evaluate --holdout-manifest` is implemented. Its receipt binds the declaration to the result (`IMPLEMENTATION_STATUS.md:117-151`).

### 6.6 The suite gym contract, assembled (INFERENCE)

| Element | Suite consensus | Refinery adaptation |
|---|---|---|
| Episode | No single definition: a world (robotics), a study (chemistry), a mission (FSS), a resolved decision (distributor) | **Two levels.** (1) A *scenario episode* is a horizon on deterministic virtual time with robotics E-1 to E-9 step semantics. A step is one control interval: hourly for operations, daily for scheduling. (2) A *campaign* spans episodes and carries an α budget, sealed confirmation scenarios and prediction seals: monthly LP plans, crude-slate buys, turnaround timing, capex. |
| Observation | Typed channels; access classes; sealed truth; knowledge state on every value | Tags with unit, sample age and validity; lab assays that have not returned are `unknown` (FSS lattice), never a default; DCS versus lab versus planning-model views. The hidden plant state is `evaluation-only`. |
| Action | Checked before mutation; proposed and applied values both logged; agents prepare, the authority commits | Setpoints, feed rates, cut points, blend recipes, tank moves, nominations, crude purchases, maintenance deferrals. Each is a two-phase `SendPermit`, and a refusal carries a code and ranked repairs. |
| Reward or score | Requirements decide; rewards train; scorecard columns; no single scalar | Acceptance: product specs at custody transfer, permit limits and safety envelopes as requirement verdicts. Training signal: margin rate integrated over simulated time. Economic score: gross margin, EBITDA or ROIC through FA-style books. Null arms: last period's LP plan, max-throughput rule of thumb, heuristic scheduler. |
| Seeds and determinism | Five Explicits (units, seeds, budgets, versions, capabilities; `frankensim/COMPREHENSIVE_PLAN_FOR_FRANKENSIM.md:582`); a class per result | Domain DES clock and Philox streams carry episode determinism. asupersync LabRuntime covers protocol tests (§2.6-2.7). C0 for money and inventory. |
| Held-out evaluation | Sealed families, α-spending, commit before draw, receipts only | A **"Shadow Refinery"** (chemistry's Shadow Lab): the agent plans on its LP/linear model while the hidden plant runs nonlinear kinetics, catalyst decay, fouling, assay variability, outages and carrier apportionment. This *is* refining's plan-versus-actual gap. |
| Anti-gaming | Exploitation detectors on finalists | Halved time step; solver tolerance ÷10; alternate K-value method or EOS; alternate kinetic lumping; mass, energy and sulfur balance audits (`mass-created`); properties shifted within card uncertainty; check whether a ranking flips under an exact-rational LP re-solve. |
| Leaderboard | Content-addressed, grow-only, read-only view; per-agent namespaces | As in the suite. Score rows cite the episode-log root, scenario id, determinism class and runtime and solver versions. |
| Replay and evidence | `snapshot`/`restore`, minimized lab fixtures, verifiable bundles | Episode-log Merkle root plus scenario seal commitment plus scorecard. A `frefine-verify` re-derives the score offline. |
| Human and rival parity | One verb registry across CLI, MCP and TUI; Gymnasium-style adapter for rivals | As in the suite. A human operator can play the same episode through the TUI (operator-training lineage). |
| Budgets | Compute, error, α and lab tests; mandatory estimate; refusal with repairs | Compute (sim ticks, solver iterations), α, **lab assays** (priced), **plant tests** (priced test runs). |
| Kill gates | KILL-RLPROC (RL must beat scripted + BO by 10%) | **KILL-RLREF:** each RL task must beat an LP/MILP plus scripted-policy baseline by a declared margin, or it moves to the annex. |

Divergences the plan must resolve (FACT, then INFERENCE):
- Robotics makes the step the core; chemistry demotes it. Refining sits in between (above).
- Mining's "LabRuntime" is not asupersync's (§2.7).
- There are three determinism vocabularies (§5.11).
- Mining's seal key is deterministic (§6.4).
- There is **no shared gym crate**, so each project re-specifies one. INFERENCE: propose to the owner a shared `franken-gym-contract` schema crate (episode, scorecard, seal, receipt; Cx-free, no physics) co-owned by robotics, chemistry and refining. Default to refining-local until two siblings agree.

---

## 7. Part B0: what refining borrows from FSS and FTX

### 7.1 FSS: verified at HEAD @ 130144e84

- **Planes.** FACT: authority, cognition and effect are defined at `COMPREHENSIVE_PLAN_FOR_FRANKEN_SURVEILLANCE_SYSTEM.md:684-731`.
  - "Authority is not synonymous with 'correct physical truth'" (`:700`).
  - Cognition "cannot mutate authority directly or possess effect capabilities" (`:717-718`).
  - Effects "MUST be explicit, capability-scoped, idempotent, preconditioned, receipted … A model output can be an input to a prepared effect; it cannot be the authority to commit it" (`:731-733`).
  - The packet plane is in §6.1 (`:960-970`). Mining adopts all four planes, noting "Agents are not a fifth plane" (`mining plan:519-533`).
- **Knowledge-state lattice.** FACT, implemented: `pub enum KnowledgeState { Known, Estimated, Unknown, Conflicted, Stale, NotObservable, Redacted, Indeterminate, NotApplicable }` (`crates/fss-core/src/contract.rs:54-76`).
  - `KnowledgeStateBasis` is mandatory for redacted, stale, indeterminate and unknown (`crates/fss-core/src/agent.rs:381-395`).
  - Orthogonality: knowledge state, provenance class, hypothesis disposition, access transform and effect outcome are separate axes. "an empty result is an absence claim only with … certificates" (plan `:2478-2490`; AOM `:396-445`).
  - Mining's G-EXEC renders the state instead of a number unless the value is known or estimated (`mining plan:641-657`).
- **Anchors.** FACT, implemented: `LedgerAnchor{site_lineage, ledger_epoch, commit_sequence, adapter_registry_epoch, schema_epoch, policy_epoch, privacy_epoch, state_root}` (`crates/fss-core/src/evidence.rs:210-230`).
- INFERENCE, refinery mapping:
  - **Authority**: tank gauges, custody tickets and certificates of analysis, posted ledger entries.
  - **Cognition**: LP plans, soft sensors, agent proposals.
  - **Effect**: setpoint writes, nominations, purchases, all prepared then authorized.
  - Every observation the gym exposes carries a `KnowledgeState`. A lab result in flight is `unknown` with a basis; a stale analyzer is `stale`; a reconciliation conflict is `conflicted`. Scoring rewards correct abstention.

### 7.2 FTX: verified at HEAD @ 08c89781

- FACT: lifted FrankenSim code gets "a provenance header on every lifted file naming the source path and commit" (`AGENTS.md:176`). The list includes fs-sparse LDLᵀ, `fs-math/src/det.rs` deterministic elementary functions, and `fs-ad` dual numbers as the gradient oracle (`COMPREHENSIVE_PLAN_FOR_THE_DESIGN_OF_FRANKENTEXTILES.md:468-485`, `:652`).
- FACT: four claims are never conflated: Parity, Physics, Fit and Performance. "A failure is a failed cell, never an excluded cell" (`:141-160`).
- FACT, the budget lesson has got **worse** since mining's R5:
  - the plan is now 6,364 lines, of which §25 (`:824`–`:6357`) is about 87%; mining quoted 82%;
  - `crates/` holds about 550.7k lines of Rust, against the 324k mining quoted (`mining plan:6514`), across 2,455 commits;
  - mining's response is §0.7: the delivery log lives in `docs/delivery/`, never in the plan; plus RISK-25, a budget-overrun protocol (`mining plan:198-203`, `:6528`, `:7460`).
- INFERENCE:
  - Adopt FTX's "one physical authority": **one crude-assay and stream-property authority** feeds the LP, blending, process models, product certification, inventory valuation and custody.
  - Supplier offers become immutable dated observations bound by content hash to an assay revision.
  - The acceptance test "fixed refinery, swap crude slate" requires every consumer to update, every digest to change, and no stale cache to survive.
  - Write the plan with mining's §0.7 hygiene from day one.

---

## 8. Part B1: franken_chemistry, and the refining/chemistry boundary

### 8.1 Freshness

- FACT: there is no git, so files are cited by mtime. `PLAN_SPINE.md` (191 lines) was modified 2026-11-27 17:24:50. `R1_unified_crate_map_and_schema.md` 17:12. `distillations/meta_synthesis.md` 17:23. `disagreement_register.md` 17:20. `IDEA_WIZARD_30_5_15.md` 16:39. `MODES_OF_REASONING_REPORT_AND_ANALYSIS_OF_PROJECT.md` 16:52. `MOR_CASE.md` 15:45. `B3_gym.md` 14:17. `B1_substrate_and_consumption.md` 14:22.
- FACT: the comprehensive plan does not exist yet; drafters D1–D9 write parts to a scratchpad (`PLAN_SPINE.md:8`, `:184`).
- INFERENCE: chemistry names may still move. Re-verify when `COMPREHENSIVE_PLAN_FOR_FRANKEN_CHEMISTRY.md` lands.

### 8.2 Key chemistry decisions refining must respect

All FACT.

- **Thesis.** "bottom-up virtual chemistry and materials-design system, and a gym for virtual experiments". It extends FrankenSim matdb and does not fork it. "Bottom-up is the architecture; middle-out is the build order." Scale rungs run SR0 identity → SR1a group contribution/QSPR → SR1b network → SR2 meso → SR3 classical MD → SRM (QM/TB, CG/DPD, MLIP, phase field) → FrankenSim continuum through a worker (`PLAN_SPINE.md:40-52`). The flagships are a polyurethane foam (J-A) and a soft-touch coating (J-B) (`:146`).
- **Scope.** Specimen and product level only. Grep finds no reactor, distillation, flowsheet, unit-operation or plant-scale content. "ProcessRoute" means cure schedules and application (`B4_representation_and_durability.md:96`). There are no refining, petrochemical, crude or lubricant hits; "FCC" there means a face-centred-cubic lattice. Regulatory, toxicological and safety certification are out of scope (`planning/brenner/intake/question_of_record.md:55`; `MOR_CASE.md:32-33`).
- **Codenames and crates** (`PLAN_SPINE.md:101-113`, spot-checked):

  | Codename | Area | Crates |
  |---|---|---|
  | Alembic | Identity | `fchem-elements`, `-formula`, `-molgraph`, `-polymer`, `-formulation`, `-registry`, `-specimen`, `-io` |
  | Assayer | Claim authority | `fchem-claim`, `fchem-admit` |
  | Stockroom | Packs | `fchem-packs`, `data/chemdb`, `data/chemreg` |
  | Ladder | Scale rungs | `fchem-rung-{gc,network,meso,md}`, `fchem-thermo-bridge` |
  | Patina | Durability | `fchem-durability` |
  | Bench | The gym | `fchem-protocol`, `-arena`, `-gym`, `-ir`, `-ledger` |
  | Airlock | Runtime and worker | `fchem-runtime`, `-wire`, `-fsim-client`, `workers/fsim-worker` |
  | Titration | Verification | `fchem-vv` |
  | Hood | Agent surface | `fchem-cli` (`fchem`, `fchemd`), `fchem-mcp` |

  27 main crates plus 2 worker crates plus 1 MCP crate, phased in by month 12 (`R1:60-149`).
- **Load-bearing ADRs** (`R1:15-28`, `:131-140`):
  - ADR-010: "Kinetics algebra belongs to fs-thermochem and is reached only through `fchem-thermo-bridge`".
  - INV-SUB-02: fs-thermochem owns species, EOS, phase equilibrium, kinetics algebra and conservation, and "FrankenChemistry composes these and never re-implements them".
  - ADR-011: no edits to fs-material or fs-couple.
  - ADR-012: FrankenSim is consumed by exact git rev, never by path.
  - ADR-019: "Consume, never fork"; sibling changes are upstream asks (UA-*).
- **Key schema** (`R1:307-415`):
  - IDs are `fs_blake3::ContentHash` over canonical encoding, written `fchem:<kind>:<hex64>`, with the full 32 bytes always kept.
  - `MoleculeId` keeps stereo and tautomer indeterminacy explicit.
  - `IngredientRef = MoleculeId | PolymerSpecId | PCM subassembly | opaque grade + spec revision`.
  - matdb `MaterialStateId` fields: `chemistry = fchem:formulation:<hex>`, `process = fchem:route:<hex>`.
  - Property keys are snake_case without a `fchem_` prefix, and **method is part of identity** (`tg_dsc_midpoint` ≠ `tg_dma_tan_delta_peak`).
  - Claims are origin × form × `UsePermission`. Positive authority exists only as an `AdmittedColor` minted by `fchem-admit`.
  - No-laundering rules: NL-01 (computed values are never observations), NL-05 (chemdb refuses provenance that resolves to a `RunReceipt`), NL-08 (computed transient packs carry a sidecar).
- **Gym atom.** "The gym's atom is a protocol run: a virtual standard test on an identified specimen with an exposure history, producing an observation record symmetric with a real lab record" (`PLAN_SPINE.md:62-65`). §6.3 has the rest.
- **Hood.** One data-driven verb registry for CLI and MCP: `catalog.*`, `protocol.*`, `specimen.*`, `task.*`, `study.{check,estimate,run,status,cancel,explain}`, `eval.*`, `predict.{seal,list,score}`, `lab.sheet`, and owner-only `campaign.open/close` and `ingest.observation`, which are not exposed over MCP. Long verbs return job handles, and refusals carry `FCHEM-REF-101…850` codes. `fchem-mcp` talks to `fchemd` over a local socket and links no gym core (`B3:527-600`; `R1:27`, `:100`).
- **Airlock.**
  - The worker is a separate Cargo workspace on FrankenSim's pin, persistent and batched; per-call spawn is forbidden (`B1:252`).
  - Request frame `FCHEMWK` v1: protocol version, corpus seal, stack lock, and a batch of `EvalItem{specimen, model_pack, protocol}` plus a `KernelBudget`. Response: `Ok{result_pack, uncertainty, sensitivities}`, `Refused{code}` or `Cancelled{completed, partial_pack}`.
  - Invariants: I-W1 no bare floats; I-W3 seal or lock mismatch refused before evaluation; I-W4 at most 12 request kinds; I-W5 byte-identical results within the determinism class. Overhead target is ≤1 ms per item. G-WK-02 RECONV moves the worker in-graph only after convergence (`B1:425-505`; `meta_synthesis.md:154-155`).
- **Runtime.** `fchem-runtime` is "the only constructor of `asupersync::Cx`", with regions per study, experiment and worker session, budgets and lab replay (`R1:84`; `B1:323`). Chemistry identifies three unrelated `Cx` types, `asupersync::Cx<Caps>`, `franken_kernel::Cx<'a,C>` and `fs_exec::Cx<'s>` (`B1:386-399`). §2.5 confirms the `franken_kernel::Cx` signature at 0.7.0.

### 8.3 Where refining overlaps chemistry, and who owns what (INFERENCE)

| Area | Chemistry today (FACT) | Refining need | Proposed owner |
|---|---|---|---|
| EOS, flash, NASA-9, kinetics algebra | Consumes fs-thermochem through one bridge; owns none | PR/SRK, K-values, VLLE, steam, enthalpy | **FrankenSim** (fs-thermochem), consumed directly by refining through `frefine-thermo-bridge`. Refining does **not** go through chemistry. |
| Petroleum characterisation | None | Assays, TBP/D86/D2887/D1160 curves, pseudo-cuts, correlations | **Refining.** Graduates upstream to fs-thermochem as a "pseudo-component pack family" ask. |
| Lumped and LHHW kinetics | ADR-010 forbids local rate-law algebra; UA-06 and UA-07 filed | FCC 4- or 10-lump, HDS/HDN LHHW, reforming, hydrocracking, coking, catalyst deactivation | **Interim: refining-local** in an L3 reactor crate with a graduation bead, because fs-thermochem refuses fractional-order global laws and has no integrator. **The owner must rule** whether this exception to chemistry's ADR-010 philosophy is acceptable suite-wide. |
| Reactor and dynamic integration | Not in scope | ODE and DAE reactor and unit dynamics | **Refining** (fsci-integrate plus its own DAE). |
| Catalysts | Only a polyurethane formulation role (`IDEA_WIZARD:299`); no heterogeneous catalysis; QM gated | Catalyst as a stateful asset: activity, coke, metals, cycle length, regeneration, change-out economics | **Refining.** Catalyst *materials design* belongs to neither. |
| Petrochemical integration | Molecule identity and properties only | Reformate → BTX, FCC propylene and splitter, cracker-feed specs, crude-to-chemicals | **Refining**, for the units inside the refinery fence. Defined species may carry an optional chemistry `MoleculeId`. A future petrochemicals sibling would own downstream plants. |
| Polymers | Owns `PolymerSpecId`, BigSMILES, network rungs | Sells monomer-grade streams; polymer-modified bitumen and VI improvers | **Chemistry.** Refining stops at the monomer or bitumen grade. |
| Base oils and lubricants | `FormulationSpec`; a third flagship can be added as data (`PLAN_SPINE.md:171`) | Base-oil production and specs (KV40/KV100, VI, pour point, Noack, API group) | **Refining owns base-oil production and grade specs. Chemistry owns finished-lubricant formulation.** Hand-off at the base-oil grade. |
| Fuel blending | None | Volumetric and blend-index blending, regulatory specs, LP and MINLP | **Refining.** Do not reuse `fchem-formulation`: its mass-fraction simplex and polyurethane-specific ingredient kinds do not fit. Copy its exact-rational closure idea. |
| Lab QA protocols | Closed `ProtocolFamily` over 7 materials kernels | D86, D2887, D1160, D2892, RVP, octane (D2699/D2700), sulfur, flash, pour/cloud, D445, MAT (D3907) | **Refining**, copying the *pattern* (card = data, BLAKE3 id, observation symmetric with a real CoA). |
| Durability and integrity | Patina forecasts, never service life | Corrosion, risk-based inspection, fitness-for-service | **Refining**, copying the pattern (remaining life is a forecast object). Materials data stays in fs-matdb. |

### 8.4 Interface contracts (INFERENCE)

1. **Identity.**
   - `AssayId = frefine:assay:<hex64>` over canonical method-keyed curves.
   - `PseudoComponentId = frefine:pseudo:<hex64>` over (assay, cut interval, basis, characterisation method, correlation-set id).
   - `StreamStateId`.
   - `ComponentRef = Defined{fs_qty::SpeciesId, Option<fchem MoleculeId>} | Pseudo(PseudoComponentId) | Opaque{grade, spec_rev}`.
   - **A pseudo-component is never a `MoleculeId`**, because it has no graph.
   - Start with `fs_qty::SpeciesId` plus a local defined-species table, and adopt chemistry's Cx-free `fchem-elements`, `-formula` and `-molgraph` by git rev only after they exist (`R1:62-64`). They are unwritten today.
2. **Refining → chemistry** (base oil, bitumen, solvent grades).
   - Delivered as matdb `material-tsv-v1` packs with id prefix `frefine-` and `MaterialStateId{chemistry: "frefine:grade:<hex>", process: "frefine:route:<hex>"}`.
   - Chemistry ingests them as `IngredientRef::OpaqueGrade{grade, spec_revision}` (`R1:316`).
   - Simulated properties are `Estimated` and enter chemistry only as NL-08 computed transient packs. Measured certificates are `Measured`.
3. **Chemistry → refining** (group-contribution or QSPR estimates for defined species missing data).
   - Delivered as `Estimated` claims with at most `SeedPrior` or `Rank` permission.
   - Refining's property package must carry `Estimated` through and never upgrade it.
4. **Cross-project calls** go through chemistry's Hood only (`fchem` JSON lines or the `fchemd` socket). Never link `fchem-gym` or `fchem-claim`.
5. **Workers.** Refining runs **its own** FrankenSim worker at its own pin and salt. Sharing chemistry's worker would create a three-way pin coupling. Copy the Airlock invariants I-W1 to I-W5 and the frame discipline, under a different name.
6. **Co-filed upstream asks.**
   - Join chemistry's UA-05 (`species-v2`), UA-06 (`kinetics-v2`), UA-07 (fractional orders), UA-11 (parameter uncertainty), UA-17 (CRPS/Brier), UA-19 (asupersync 0.7.0) and UA-24 (determinism classes and replay) (`R1:454-467`).
   - Add refining-only asks: SRK, Grayson–Streed or Chao–Seader, a free-water VLLE flash, a global flash certificate, a pseudo-component pack family, and a lumped/LHHW law family.
   - Qualify bare ids across repos, for example `UA-FCHEM-07` versus `UA-FREFINE-01`. Prefer one shared upstream-ask register.
7. **Collision list.**
   - `fchem` prefixes and the `FCHEM-*` codes.
   - Chemistry's codenames (avoid **Assayer** in particular) and mining's (Bedrock, Adit, Strata, Highwall, Pushback, Headframe, **Crucible**, Freeboard, Muster, Touchstone, Bullion, Helm, Hallmark, Portal, Testpit).
   - Chemistry's semantic words "ProcessRoute", "Specimen" and "Protocol". Call crude routing `RoutingPlan`, because both projects write `MaterialStateId.process`.
   - Unprefixed property keys. Use method-keyed names such as `flash_point_pmcc_d93`, `vapor_pressure_reid_d323`, `distillation_t50_d86`.
   - "Foil", which in chemistry means the null-comparator materials (`PLAN_SPINE.md:62-65`; IW-04). A `foil-` crate prefix would make cross-repo prose ambiguous.
   - Keep M0–M6 as phases, never months, and use identical C0–C4 meanings.

---

## 9. Part B2: pipelines and railroads

### 9.1 State

- FACT: `franken_pipelines/` contains only `deep_research_prompt.md` (286 lines) and `deep-research-result-chatgpt.md` (587 lines, 10,312 words), both modified 2026-11-27 13:33. No planning, no git.
- FACT: `franken_railroads/` contains `deep_research_prompt.md` (362 lines, 2026-11-25 14:05) and `deep-research-results-chatgpt.md` (559 lines, 2026-11-25 15:01). No planning, no git.
- INFERENCE: both are one step behind refining. The boundaries below would be the first written ones, and both projects should ratify them.

### 9.2 What the research establishes

**Pipelines.** All FACT, `franken_pipelines/deep-research-result-chatgpt.md`.
- Scope is US midstream, with interfaces to refineries, petrochemicals, LNG and exports. Research cutoff 2026-11-26 (`:3`).
- Throughput depends on viscosity, gravity, temperature, pump curves, MAOP, drag-reducing agent, batch sequence and tankage. "A product pipeline also loses effective capacity to interfaces and transmix. Quality-bank provisions allocate economic consequences of commingling. Linefill is not ordinary working inventory … may belong to shippers or the pipeline" (`:166`).
- Ownership: "A refinery may own captive pipelines; a marketer may own no physical infrastructure but hold the firm transport" (`:61`). Services, owners, schedulers and pricing are tabulated at `:84-92`.
- Regulation: FERC regulates interstate oil-pipeline rates under the ICA, and PHMSA regulates safety (`:321`). The liquids index is "PPI-FG minus 0.55%" from 2026-07-01, with a 2026-27 multiplier of 1.014290 (`:331`). Rate data is in FERC Form 6, page 700 (`:369`).

**Rail.** All FACT, `franken_railroads/deep-research-results-chatgpt.md`.
- Petroleum moves by unit train or merchandise service, driven by "Refining, pipeline constraints", with "Tank cars, hazmat, cyclic/policy risk" (`:76`).
- Price layers: linehaul, fuel surcharge, switching, demurrage, storage and accessorials. Railroad demurrage "should not be conflated with ocean-container detention" (`:96`).
- Equipment: private and lessor tank-car fleets; the Umler registry holds 2.1M records (`:184-186`). The STB 2024 reciprocal-switching rule is 49 CFR Part 1145 (`:206`).
- On automation: "A language model can extract terms but a deterministic engine should perform the money calculation" (`:439`).

### 9.3 Proposed boundary (INFERENCE)

**Principle.** Split on **custody and contract**, not on physical assets.
- **Refining** owns everything inside the refinery fence and its captive logistics: crude and product tankage, the blend header, refinery-owned racks and docks, captive or affiliate lines modelled as refinery assets, and refiner-owned or leased private tank cars as assets and leases. It also owns the **shipper** role: shipper of record, nominating party, owner of commodity and linefill in transit.
- **franken_pipelines** owns the carrier side: common-carrier and dedicated lines, carrier tank farms and terminals, tariffs and indexing, the scheduling cycle, batching, transmix and the quality bank.
- **franken_railroads** owns the rail carrier side: network, switching, car cycle, the demurrage engine and hazmat routing.

**Exchange records.** A versioned schema registry or contract crate, not a code dependency:

| Interface | Shared record |
|---|---|
| Nominations | `Nomination{shipper, grade, origin, dest, cycle, volume_bbl, window}` → `Allocation{accepted_bbl, prorated_pct, reason}` |
| Custody quality | `CustodyTicket{meter, temp_corrected_vol, API, S, CoA_ref, knowledge_state}`. A missing assay is `unknown`, never a default. |
| Linefill | `LinefillPosition{segment, owner, bbl, valuation_basis}`. The inventory is booked through FA. |
| Tariffs | `TariffRef{carrier, FERC_no, rate, effective, index_multiplier}`; ship-or-pay and MVC deficiency events |
| Terminals | `ThroughputAgreement`, `BerthSlot` |
| Rail | `CarEvent{car_id (Umler mark+number), event, constructive_placement_ts}`; `DemurrageInvoice`, computed deterministically |
| Identifiers | One crosswalk registry: EIA refinery ids, EPA FRS, SEC entities, PHMSA operator ids, FERC tariff numbers, STB/rail node codes, Umler marks, SPLC/FSAC station codes. Uncertain matches are flagged. |

**In the gym.** Pipelines and rail are **stochastic exogenous services**: apportionment notices, transit-time variance, transmix penalties and car-cycle variance are drawn from sealed scenario parameters. Refinery agents take shipper actions: nominate, divert, buy rail capacity, hold inventory. Carrier-side optimization (batch sequencing, yard planning) stays in the siblings and is used only as a scenario generator or oracle.

**Scheduling ownership.** Refinery crude scheduling (tank-to-CDU feed, arrival windows, blend recipes) belongs to refining. Pipeline batch sequencing belongs to pipelines. The coupling is the nomination and allocation exchange, never a joint model.

---

## 10. Part B3: franken_forestry

- FACT: no git. It contains `deep_research_prompt.md` (192 lines, 2026-11-25 14:05), covering US forestry, timberland and forest products, and `deep-research-result-chatgpt.md` (852 lines, 10,491 words, 2026-11-25 21:55), "U.S. Forestry, Timberland and Forest Products: Integrated Underwriting Report".
- FACT: it also has empty `planning/{research,mor,brenner}/` directories created 2026-11-27 17:45, and a `.ee` hook-state file recording `"outcome":"command_error"` at 2026-11-27T22:39:46Z.
- INFERENCE: forestry is in the same planning wave as refining, with no plan or code. Overlap is negligible: renewable-diesel and SAF feedstock competition, and pulp-mill chemical recovery. Treat renewable feedstocks as an external market. No boundary is needed now.

---

## 11. Consolidated recommendations for the FrankenOilRefining plan (INFERENCE)

| # | Recommendation | Gate or evidence |
|---|---|---|
| 1 | Pin asupersync `=0.7.0` with `[patch.crates-io]` and a one-package-id CI gate. Match chemistry's universe and co-file UA-19. | Month 1: the first asupersync-linked crate compiles, exactly one package id. Do **not** repeat mining's metadata-only pin. |
| 2 | `frefine-runtime` is the only constructor of `asupersync::Cx`. Kernels are Cx-free, with `Checkpoint` and a kernel budget. Plant step regions hold no IO or REMOTE (enforced since 0.6.0 by ASUP-E009 and `ChildRegion<Caps>`). | Lab test asserting each region's capability mask; keep the `check-caps` lint. |
| 3 | A domain DES clock (integer ticks, Philox streams, Cx-free) is the episode-time and leaderboard authority. asupersync `LabRuntime` covers protocol and concurrency tests: seeds 0..999 in CI with DPOR, and only the 12 fed oracles count. | A replay test: same scenario plus seed gives the same episode-log root across asupersync patch versions. |
| 4 | MCP is a separate fastmcp 0.14 (asupersync 0.6.2) binary over a local socket. FA and fgdb run as subprocesses. frankensearch runs out of process. | A parity gate (CLI = MCP = TUI). |
| 5 | Persistence: an append-only hash-chained episode log as authority, with fsqlite (exact rev on 0.7.0) as projection. No `FOR SYSTEM_TIME` replay. One connection per worker. | Crash at every publish boundary, then recovery. |
| 6 | Build a refinery planning engine: sparse dual simplex with presolve and warm start, SLP or distributive recursion, B&B with cuts, an active-set or ADMM QP, and an exact-rational final re-verify. Use fsci `linprog`/`milp` and fmine-lp PDLP as oracles. Ask the owner whether it should be a shared suite crate. | Differential tests against fsci on small instances. A certified dual bound on large ones. A leaderboard score is unchanged under exact re-solve. |
| 7 | Build an index-1 DAE integrator (Radau IIA with mass matrix), or commission it upstream from fsci. Until then, label ODE-relaxed dynamics as a lower-fidelity rung. Wrap the `fn`-pointer events and Jacobians. | Dynamic column benchmark against a reference trace. |
| 8 | Refining owns petroleum characterisation and lumped kinetics. EOS and flash come from fs-thermochem through one bridge crate and refining's own worker. Co-file the thermo asks with chemistry. The owner rules on the lumped-kinetics exception. | One assay authority feeds every consumer ("swap crude slate" acceptance test). |
| 9 | Lift mining's reconciliation (raised caps), NUTS and seal harness with provenance headers. Hold seed roots server-side. | Lift registry with source path and commit. |
| 10 | Gym: a two-level contract (stepping scenario episodes inside α-budgeted campaigns). Robotics E-1 to E-9 semantics; chemistry's verdict, null-arm, lane and Shadow-Lab machinery as a "Shadow Refinery"; FSS knowledge states on every observation; FSS `QL-AGENT-001` agent metrics; KILL-RLREF. | Scorecard columns and two denominators. Exploitation detectors on finalists. |
| 11 | Determinism vocabulary: chemistry C0–C4, mapped to mining's classes. C0 for money and inventory, at least C1 for leaderboard trajectories. | A class on every certificate. |
| 12 | Naming: avoid chemistry and mining codenames, the `fchem` prefixes, "foil", "Assayer", "Crucible", "ProcessRoute" semantics and unprefixed property keys. Suggested prefix `frefine-`, for the owner to decide. | — |
| 13 | Pipelines and rail: a custody and contract boundary with typed exchange records, modelled as stochastic exogenous services in the gym. Draft a joint ratification note to both siblings. | — |
| 14 | Plan hygiene: delivery logs outside the plan (FTX now at about 87% of plan in one section, 550k lines of Rust). | A plan-size budget row. |

## 12. Open questions for the owner

1. Should refining's LP/MILP/QP engine be a **shared suite crate** (a franken optimization library) rather than refining-local? Chemistry and pipelines would both use it, and mining's `fmine-lp` says "MILP, QP and decomposition are later slices".
2. Should there be a shared **gym-contract schema crate** (episode, scorecard, seal, receipt) co-owned by robotics, chemistry and refining?
3. Is refining's interim **local lumped-kinetics exception** to chemistry's ADR-010 ("no local rate-law algebra") acceptable suite-wide?
4. Does RULE 1.1 (≤16 GiB, ≤8 cores, ≤1 h per run) apply to refining episodes? A year of daily LP solves plus kinetics must fit, or campaigns must be chunked into resumable runs.
5. When will fastmcp, frankensearch, fgdb and FA move to asupersync 0.7.0 (UA-19)? This sets how long the multi-process posture lasts.
6. Should the asupersync mega-skill's status card (last reconciled 2026-09-23) be refreshed before swarm agents use it for refining work?
7. What is the crate and ID prefix (`frefine-` versus alternatives), given chemistry's "foil" term?
