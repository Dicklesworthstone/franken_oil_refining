# `forl-runtime`

Layer S1, codename Piperack. Sole FORL crate naming `asupersync =0.7.0` (§58, §60.3, BD-033).

## Charter

The one `Cx`; typed §58.4 region rows, and jobs that run in their region with its capabilities; `JobBudget` (919 `job_budget_undeclared`) and cumulative `BudgetLedger` / `CxMeter`; §58.6 cancellation mapping (`903`, `905`) and two-phase commit atomicity; scratch files charged against the job's disk quotas before they are written; C0 cross-ISA keyed Philox4x32-10 seed tree; production `OsEntropy` / lab `DetEntropy` binding and 719 `runtime_entropy_mismatch` attestation; `LabRuntime` and `DporExplorer` harness with X2 #34 fixed-lane coverage ratchet.

## Inputs and outputs

- **Inputs:** a `JobBudgetDecl` from whoever submits a job; the folders of the two scratch roots, which the caller takes from `$BUILD_SSD` and `$BIG_SCRATCH`; a `RootSeed` and the canonical bytes of a key; for the lab a scenario, its seeds and the commit's digest. The crate reads no environment and knows no path.
- **Outputs:** a job's result or its refusal; `RuntimeOutcome` of a cancellation; keyed streams and their digests; `EntropyReceipt`; `ForlLabReport` and `LabCoverageReceipt`; the scratch files that a job finishes.

## Refusals

| Code | Exit | When |
|---|---|---|
| 903 `work_budget_exhausted` | 4 | work, polls, attempts or a scratch quota are spent, over all attempts of the job together, or a task of the job has had all its turns |
| 905 `effect_indeterminate` | 9 | a cancel during a commit, or a resource that fails after an effect outside may have happened. It is settled by a query before any retry |
| 919 `job_budget_undeclared` | 2 | a job without a `JobBudget` |
| 719 subcase `runtime_entropy_mismatch` | 3 | a production runtime whose source of entropy is not the system's, or not the one in its receipt |
| 901 `stack_lock_mismatch` | 8 | the clauses of `G-SUB-RESOLVE` are asked for on other locks than the admitted ones. Nothing runs then |
| 904 `worker_generation_stale` | 6 | a worker of an earlier or cancelled generation wants to publish |

A wall limit that is over is a cancellation and no refusal. `BudgetError` keeps the runtime's reason for every stop, and `cancel_kind` gives it back for `map_cancel_kind`. `RetryPolicy` counts attempts, so one attempt is a job without a retry, and none is not a policy.

## API

- **Budgets (`budget`):** `JobBudgetDecl`, `JobBudget`, `RetryPolicy`, `ScratchQuota`, `ScratchRoot`, `BudgetLedger`, `BudgetAttempt`, `BudgetError`, `BudgetResource`, `CancellationReason`.
- **Scratch files (`scratch`):** `ScratchFolders`, `ScratchFile`, `ScratchMeter`, `ScratchError`. A write past the quota refuses 903 and writes nothing, and a root without a quota has no file at all. A file gets its name when it is finished; until then, and after a refusal, there is none of that name. A job that has stopped starts and finishes none. A process that is killed leaves `NAME.unfinished`, and the name stays taken until somebody removes it.
- **Regions (`regions`):** `RegionRow`, `RegionSpec`, `RegionCaps`, `SupervisionPolicy`, `REGION_ROWS`, `validate_region_rows`, typed `CapSet` aliases (`StoreCaps`, `ScenarioVaultCaps`, `PlantStepCaps`, `AgentSessionCaps`, `ScoringCaps`, `SolverCaps`, `WorkerBridgeCaps`, `FinanceBridgeCaps`, `OperationsCaps`), `JobRegion` with one type for each region that a job can run in (`StoreRegion`, `ScenarioVaultRegion`, `PlantStepRegion`, `AgentSessionRegion`, `ScoringRegion`, `SolverRegion`, `WorkerBridgeRegion`, `FinanceBridgeRegion`, `OperationsRegion`), and `enter`, which narrows a context to a region in its type and in what it carries. The compiler checks that each type grants what its row says, and no other crate can declare one.
- **Runtime & Cx (`cx`):** `ForlRuntime` (`production`, `production_with_entropy`, `lab_profile`, `block_on_job`, `is_quiescent`, `drain_root_region`, `shutdown_drained`), `stopped_by`, `under_obligation` (commits on `Ok`, aborts in every other case), `CxMeter<'a, Caps>` implementing `forl_types::WorkMeter`, `JobBudget::to_asupersync_budget`, `EntropyReceipt`, `attest_production_entropy` (719 `runtime_entropy_mismatch`), `enter_world_step_strict_entropy`, `RuntimeOutcome`, `map_cancel_kind` (all 11 `CancelKind` variants), `TwoPhaseCommitBuffer`.
- **Clauses (`clauses`):** `ask`, a question to a `GenServer` that ends with the job and gives the outcome of §58.6 if no answer comes; `RestForOne`, the children of a region in the order in which they start, as asupersync's own `ManagedSupervisor`; `GenerationFence` and `GenerationToken`; `lock_digests`, `ExpectedLockClosure`, `LockClosureMode`, `verify_lock_closure_preflight`, `LockPreflightReceipt`.
- **Seed tree (`seed_tree`):** `RootSeed`, `SeedTree` (`stream` takes the canonical bytes of a key, such as forl-gym-contract's `StreamKey`), `PhiloxStream`, `philox4x32_10` (C0 cross-ISA Salmon et al. SC11 Philox4x32-10).
- **Lab harness (`lab`):** `ForlLabConfig`, `ForlLabReport`, `run_lab_scenario`, `cancel_region`, `DporCampaignConfig`, `LabCoverageReceipt`, `check_coverage_ratchet`, `run_dpor_campaign`.

## Invariants

- Sole importer of `asupersync =0.7.0` (`INV-RT-01`, `INV-RT-02`, L-4); `sqlite` feature disabled (L-5).
- No K crate names asupersync or a `Cx`; `xtask check-caps` holds that (`INV-RT-03`).
- Every job carries a `JobBudget` (`INV-RT-05`). The attempts that share a `BudgetLedger` are charged to it together.
- `#![forbid(unsafe_code)]` at the crate root (L-11).
- `RANDOM` only in `ScenarioVaultRegion`; no `TIME` in `PlantStepRegion` and `ScoringRegion` (INV-TIME-06). With the context that a job is given, another use does not compile. `Cx::current()` has a type that grants everything: what it carries is narrowed, but asupersync lets `now` and the `random_` calls go by the type alone. So a job uses the context it is given.
- A job ends with everything it started. `block_on_job` runs it in a region of its own; when it ends, also by a panic, the tasks it did not wait for are cancelled and drained before the call returns.
- A job that was stopped, or that ends after its wall limit, gives no result. What it did outside before stays done, so a job that commits something and is then stopped has to be asked about it before a retry (905).
- An obligation that `under_obligation` opens is settled, also when the work panics or is given up.
- A question that `ask` puts to a server ends no later than the budget of the task that asks. A task without a deadline waits as long as the server lives.
- Under `RestForOne` a child that fails restarts with every later one. At the end the children are joined from the last to the first, and none is left.
- No AS wall time or `trace_fingerprint` in any C0/C1 record emitted by this crate (`INV-RT-04`).
- FORL dependencies: `forl-types` only (§60.3).

## Determinism

- `seed_tree` is C0 (`C0ExactCrossIsa`), verified against SC11 Philox4x32-10 KATs and an independent Python/`b3sum` golden vector (`tests/fixtures/bd_033/seed_tree_golden.json`).
- `CxMeter` polls `Cx::checkpoint()` strictly at cumulative charge-count boundaries, never on wall time.
- Strict-entropy mode (`enter_world_step_strict_entropy`) makes the system's entropy panic in the whole process while a world is stepped. No world uses it yet: the season in `forl-world` runs without asupersync.
- A task that panics in the lab counts as a failure of its run, and so does a run whose recording is not whole. A sweep asks all 12 oracles after every run, and each finding names its seed.
- The clock of the lab is virtual: a sweep gives the same bytes at any time of day. To asupersync's generators the seeds 0 and 1 are one.
- In BD-033's scenario `drain` the tasks share nothing, so all its schedules are one class. The ratchet says something only for `commit`.
- `run_dpor_campaign` catches a run that ends in a panic, names its seed, and goes on with the next seed. The panic itself still prints to standard error.

## Budget

4–8 kLOC M6 target (§60.3). Every job declares cores, memory, and wall time (§72.2 rule 8).

The runtime clauses of `G-SUB-RESOLVE` (BD-281.1) run in `tests/bd_281_1.rs` and, bound to a lock set (`Cargo.lock`, `franken-stack.lock` and the locks of the islands, in the digest that a receipt calls `stack_lock`), in `scripts/e2e/bd_281_1_runtime_clauses.sh`. Both run the scenarios of `examples/bd_281_1`: asupersync's own servers, finalizers, races and supervisors, with six planted faults that the same checks have to find. In the candidate mode the script asks for BD-039's receipt: it has to say pass for the same lock set on the same host.

What the limits of a job do not do:

- Cores and memory are declared and not enforced.
- A stop is cooperative. A job that never asks at a checkpoint runs on, and `block_on_job` waits for it; it only loses its result.
- Each call of `block_on_job` is a job with all of its budget. A runtime runs one job at a time, and a job waits for no other: a second one, from another thread or from inside a job, is not admitted, also not by another runtime.
- `BudgetLedger` knows the time that its caller reports. `block_on_job` measures its own.
- asupersync counts turns for each task by itself, so a child has as many as the job. A checkpoint in the last turn already refuses.

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "budget_and_seed", paths = ["src/budget.rs", "src/regions.rs", "src/seed_tree.rs"], forbid_imports = ["cx_and_clauses", "lab"] },
  { name = "cx_and_clauses", paths = ["src/cx.rs", "src/clauses.rs", "src/scratch.rs"], forbid_imports = ["lab"] },
  { name = "lab", paths = ["src/lab.rs"] },
]
```
