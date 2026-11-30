# `forl-runtime`

Layer S1, codename Piperack. The first BD-033 implementation provides validated
job declarations and deterministic cumulative budget accounting (§58.3, §58.5).

## Charter

The one `Cx`; regions; `JobBudget` (919 `job_budget_undeclared`); cancellation; the seed tree; the lab harness. (plan §60.3)

## API

`JobBudget::new` validates a `JobBudgetDecl` with positive core, memory and wall
envelopes. Work, cancellation-probe and per-root scratch quotas may explicitly be
zero. `RetryPolicy` declares a maximum attempt count including the initial attempt.
`BudgetLedger::new` requires a declared budget; absence produces registered refusal
919 with exit 2. Its cancellation-probe cadence must be positive.

One non-Clone `BudgetLedger` retains work, charge counts, probes, elapsed time,
attempts and scratch-write accounting across every retry. `begin_attempt` lends an
exclusive `BudgetAttempt` implementing the S0 `WorkMeter` trait. Work and scratch
must be charged before consumption; repeated writes consume quota again. Checked
arithmetic prevents overflow from restoring allowance. Exhaustion is sticky and
produces registered refusal 903 with exit 4 and the exhausted resource's details.

Cancellation probes run at deterministic cumulative charge counts, including
across retries. Explicit cancellation, a failed probe or an abandoned attempt stops
the ledger. An active-attempt marker also detects a forgotten guard whose destructor
never runs. A caught probe panic cannot lead to a successful finish.

The caller reports monotonic elapsed nanoseconds from the same job start, including
retry delays. Regressing or overflowing reports stop the job. Reaching the declared
wall deadline produces `Cancelled(Deadline)`, separately from work exhaustion.
`finish` records elapsed time and cannot turn an ignored terminal error into success.

## Implementation boundaries

The ledger performs no IO, samples no clock and starts no tasks. The caller must
provide faithful elapsed-time reports and a trusted cancellation probe. Core and
memory declarations are not OS reservations; scratch accounting does not intercept
filesystem writes. Integration with the pinned asupersync Cx, runtime regions,
cancellation drain, seed tree, entropy receipts and lab admission remains open.

## Invariants

- The only crate that names asupersync (INV-RT-02, L-4). Exactly one asupersync package id in the main closure (INV-RT-01, L-10). asupersync's `sqlite` feature is banned (L-5).
- `#![forbid(unsafe_code)]` at the crate root (L-11, §60.5); `xtask lint unsafe` enforces it.
- FORL dependencies: forl-types (the §60.3 "FORL deps" cell). Upstream: asupersync =0.7.0.

## Budget

4–8 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).
