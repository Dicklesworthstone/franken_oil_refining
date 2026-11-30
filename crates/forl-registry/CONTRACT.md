# `forl-registry` contract (stub)

Layer S0, codename Piperack. Created at WK0 by BD-021 as an empty skeleton (§60.4). This stub names the
charter, the API, the invariants and the budget, per §60.7. `xtask lint scope` (L-9) maps module families to this
charter once it exists.

## Charter

Parsers and lints, bytes in and typed values out, for `registries/*.toml`, including typed `(TenantId, RegionId)` rows. BD-032 compiles the owner-ruling lint that BD-001's Day-1 checker anticipates. (plan §60.3)

## API

None yet: the crate is scaffolded, not implemented (§0.2). Its first public items arrive with its implementing bead.

## Invariants

- S0: no IO and no `Cx`; file loading lives in S1/V (§60.2). An unparsable registry id is refused (§60.9).
- `#![forbid(unsafe_code)]` at the crate root (L-11, §60.5); `xtask lint unsafe` enforces it.
- FORL dependencies: forl-types (the §60.3 "FORL deps" cell). Upstream: —.

## Budget

5–8 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).
