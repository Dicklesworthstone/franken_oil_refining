# `forl-runtime` contract (stub)

Layer S1, codename Piperack. Created at WK0 by BD-021 as an empty skeleton (§60.4). This stub names the
charter, the API, the invariants and the budget, per §60.7. `xtask lint scope` (L-9) maps module families to this
charter once it exists.

## Charter

The one `Cx`; regions; `JobBudget` (919 `job_budget_undeclared`); cancellation; the seed tree; the lab harness. (plan §60.3)

## API

None yet: the crate is scaffolded, not implemented (§0.2). Its first public items arrive with its implementing bead.

## Invariants

- The only crate that names asupersync (INV-RT-02, L-4). Exactly one asupersync package id in the main closure (INV-RT-01, L-10). asupersync's `sqlite` feature is banned (L-5).
- `#![forbid(unsafe_code)]` at the crate root (L-11, §60.5); `xtask lint unsafe` enforces it.
- FORL dependencies: forl-types (the §60.3 "FORL deps" cell). Upstream: asupersync =0.7.0.

## Budget

4–8 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).
