# `forl-src` contract (stub)

Layer S1, codename Fenceline. Created at WK0 by BD-021 as an empty skeleton (§60.4). This stub names the
charter, the API, the invariants and the budget, per §60.7. `xtask lint scope` (L-9) maps module families to this
charter once it exists.

## Charter

`SourceCatalogRow`, vintages, the `LicenceObligation` records and licence catalogue, the obligation-aware rights derivation (`RightsOps`: `derive`, `publishable_public`; §49.3), and the WK0 archive. (plan §60.3)

## API

None yet: the crate is scaffolded, not implemented (§0.2). Its first public items arrive with its implementing bead.

## Invariants

- Every use needs an affirmative `UseGrant` (508 `licence_taint`, §49, FE-37). The repository keeps locators only; bulk bytes live outside git (§60.7).
- `#![forbid(unsafe_code)]` at the crate root (L-11, §60.5); `xtask lint unsafe` enforces it.
- FORL dependencies: forl-types, forl-store (the §60.3 "FORL deps" cell). Upstream: —.

## Budget

10–14 kLOC (§60.3; mining §28.4 overrun protocol, §60.8). Every job it runs declares cores, memory and wall time
(§72.2 rule 8).
