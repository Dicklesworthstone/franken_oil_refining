# `forl-runtime`

Layer S1, codename Piperack. Sole FORL crate naming `asupersync =0.7.0` (§58, §60.3, BD-033).

## Charter

The one `Cx`; typed §58.4 region rows and `Cx::restrict` narrowing; `JobBudget` (919 `job_budget_undeclared`) and cumulative `BudgetLedger` / `CxMeter`; §58.6 cancellation mapping (`903`, `905`) and two-phase commit atomicity; C0 cross-ISA keyed Philox4x32-10 seed tree; production `OsEntropy` / lab `DetEntropy` binding and 719 `runtime_entropy_mismatch` attestation; `LabRuntime` and `DporExplorer` harness with X2 #34 fixed-lane coverage ratchet.

## API

- **Budgets (`budget`):** `JobBudgetDecl`, `JobBudget`, `RetryPolicy`, `ScratchQuota`, `ScratchRoot`, `BudgetLedger`, `BudgetAttempt`, `BudgetError`, `BudgetResource`, `CancellationReason`.
- **Regions (`regions`):** `RegionRow`, `RegionSpec`, `RegionCaps`, `SupervisionPolicy`, `REGION_ROWS`, `validate_region_rows`, typed `CapSet` aliases (`StoreCaps`, `ScenarioVaultCaps`, `PlantStepCaps`, `AgentSessionCaps`, `ScoringCaps`, `SolverCaps`, `WorkerBridgeCaps`, `FinanceBridgeCaps`, `OperationsCaps`), and `restrict_*` wrappers over `Cx::restrict`.
- **Runtime & Cx (`cx`):** `ForlRuntime` (`production`, `production_with_entropy`, `lab_profile`, `block_on_job`, `is_quiescent`, `drain_root_region`), `CxMeter<'a, Caps>` implementing `forl_types::WorkMeter`, `JobBudget::to_asupersync_budget`, `EntropyReceipt`, `attest_production_entropy` (719 `runtime_entropy_mismatch`), `enter_world_step_strict_entropy`, `RuntimeOutcome`, `map_cancel_kind` (all 11 `CancelKind` variants), `TwoPhaseCommitBuffer`.
- **Seed tree (`seed_tree`):** `RootSeed`, `SeedKeyPath`, `SeedTree`, `PhiloxStream`, `philox4x32_10` (C0 cross-ISA Salmon et al. SC11 Philox4x32-10).
- **Lab harness (`lab`):** `ForlLabConfig`, `ForlLabReport`, `run_lab_scenario`, `DporCampaignConfig`, `LabCoverageReceipt`, `check_coverage_ratchet`, `run_dpor_campaign`.

## Invariants

- Sole importer of `asupersync =0.7.0` (`INV-RT-01`, `INV-RT-02`, L-4); `sqlite` feature disabled (L-5).
- `#![forbid(unsafe_code)]` at the crate root (L-11).
- `RANDOM` capability confined strictly to `ScenarioVaultRegion`; `TIME` absent from `PlantStepRegion` and `ScoringRegion` (INV-TIME-06).
- No AS wall time or `trace_fingerprint` in any C0/C1 record emitted by this crate (`INV-RT-04`).
- FORL dependencies: `forl-types` only (§60.3).

## Determinism

- `seed_tree` is C0 (`C0ExactCrossIsa`), verified against SC11 Philox4x32-10 KATs and an independent Python/`b3sum` golden vector (`tests/fixtures/bd_033/seed_tree_golden.json`).
- `CxMeter` polls `Cx::checkpoint()` strictly at cumulative charge-count boundaries, never on wall time.

## Budget

4–8 kLOC M6 target (§60.3). Every job declares cores, memory, and wall time (§72.2 rule 8).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "budget_and_seed", paths = ["src/budget.rs", "src/regions.rs", "src/seed_tree.rs"], forbid_imports = ["cx_and_clauses", "lab"] },
  { name = "cx_and_clauses", paths = ["src/cx.rs", "src/clauses.rs"], forbid_imports = ["lab"] },
  { name = "lab", paths = ["src/lab.rs"] },
]
```
