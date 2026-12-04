# `forl-wire` contract

Layer S0 (substrate and formats), codename Flange. First slice scheduled at M0 (§56, §60.3, §62.6; BD-045).

## Charter

Single byte-level wire contract across all FORL process and island boundaries (INV-OWN-09): `WorkRequest`, `CheckedReceipt`, `QualifiedOutcome`, `stack_lock_preflight` (X2 #126), S0 `JobBudgetDecl` parity mirror (P1 S1 G02-44), `RunnerNeutralRun` (EDR C12), and `ReproducibilityReceipt` (`forl.receipt.v1`).

## API

- `budget`: `RetryPolicyDecl`, `ScratchQuotaDecl`, `JobBudgetDecl` with strict positive-envelope validation and canonical encoding.
- `frame`: `PreflightVerdict`, `stack_lock_preflight`, `WorkRequest`, `QualifiedOutcome`, `CheckedReceipt`, `WireError`.
- `receipt`: `RECEIPT_SCHEMA` (`"forl.receipt.v1"`), `BuildProfile`, `HostScope`, `WorkerInvariance`, `DeterminismClass`, `DeterminismClaim`, `VerificationOrigin`, `RunResult`, `RunnerNeutralRun`, `GateRunRef`, `ReproducibilityReceipt`.

## Invariants

- `#![forbid(unsafe_code)]` at crate root (L-11).
- S0 no-IO rule (L-2): bytes in, typed out; no `Cx`, no filesystem, no network, no clock.
- FORL dependencies: `forl-types` only (§60.3). Upstream: none.
- Unknown schema tags or trailing fields refuse decode; tampered derived IDs refuse integrity check.

## Determinism

C0 cross-ISA exact canonical length-delimited encoding (`forl_types::Encoder` / `Decoder`).

## Budget

2–4 kLOC M6 target (§60.3).

## Module Charter (L-9)

```charter
families = [
  { name = "root", paths = ["src/lib.rs"] },
  { name = "budget", paths = ["src/budget.rs"], forbid_imports = ["frame", "receipt"] },
  { name = "frame", paths = ["src/frame.rs"], forbid_imports = ["receipt"] },
  { name = "receipt", paths = ["src/receipt.rs"] },
]
```
