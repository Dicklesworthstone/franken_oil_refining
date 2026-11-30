# `forl-store` contract (stub)

Layer S1, codename Piperack. Created at WK0 by BD-021 as an empty skeleton (§60.4). This stub names the
charter, the API, the invariants and the budget, per §60.7. `xtask lint scope` (L-9) maps module families to this
charter once it exists.

## Charter

The append log, CAS, receipts (`forl.receipt.v1`), vintages, the migration lock (304 `freeze_without_ruling`), and the fsqlite projection. (plan §60.3)

## API

None yet: the crate is scaffolded, not implemented (§0.2). Its first public items arrive with its implementing bead.

## Invariants

- The only crate that names fsqlite (L-4). No durable schema freezes before the registry lock is ruled (ADR-017, §62.1).
- `#![forbid(unsafe_code)]` at the crate root (L-11, §60.5); `xtask lint unsafe` enforces it.
- FORL dependencies: forl-types, forl-registry, forl-runtime (the §60.3 "FORL deps" cell). Upstream: fsqlite@9433883bb3, later.

## Budget

8–12 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).
