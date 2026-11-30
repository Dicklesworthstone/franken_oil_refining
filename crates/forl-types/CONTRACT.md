# `forl-types` contract (stub)

Layer S0, codename Piperack. Created at WK0 by BD-021 as an empty skeleton (§60.4). This stub names the
charter, the API, the invariants and the budget, per §60.7. `xtask lint scope` (L-9) maps module families to this
charter once it exists.

## Charter

ID newtypes (including `RegionId`, `UnitId`, `GradeToken`), `DeterminismClass` and `HostScope` (§61.5, FE-08), the §61.5 claim parts, the canonical codec, `Digest32`, and the time types `SimTimeNs`, `SimDurationNs` and `UtcInstant` (ADR-024). (plan §60.3)

## API

None yet: the crate is scaffolded, not implemented (§0.2). Its first public items arrive with its implementing bead.

## Invariants

- S0: std plus pinned pure crates behind one importer; no `Cx`, no IO (§60.2, L-2). Durable formats live here (L-2).
- `#![forbid(unsafe_code)]` at the crate root (L-11, §60.5); `xtask lint unsafe` enforces it.
- FORL dependencies: none (the §60.3 "FORL deps" cell). Upstream: fs-blake3 (pin), later.

## Budget

8–12 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).
