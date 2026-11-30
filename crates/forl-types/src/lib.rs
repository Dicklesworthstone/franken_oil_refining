//! `forl-types` (S0, Piperack). Plan §60.3: ID newtypes (including `RegionId`, `UnitId`, `GradeToken`), `DeterminismClass` and `HostScope` (§61.5, FE-08), the §61.5 claim parts, the canonical codec, `Digest32`, and the time types `SimTimeNs`, `SimDurationNs` and `UtcInstant` (ADR-024).
//!
//! WK0 skeleton (BD-021): scaffolded, not implemented (plan §0.2). Content arrives with BD-029 onward; the crate's
//! charter, API, invariants and budget are in `CONTRACT.md`.
#![forbid(unsafe_code)]
