//! `forl-registry` (S0, Piperack). Plan §60.3: Parsers and lints, bytes in and typed values out, for `registries/*.toml`, including typed `(TenantId, RegionId)` rows. BD-032 compiles the owner-ruling lint that BD-001's Day-1 checker anticipates.
//!
//! WK0 skeleton (BD-021): scaffolded, not implemented (plan §0.2). Content arrives with BD-029 onward; the crate's
//! charter, API, invariants and budget are in `CONTRACT.md`.
#![forbid(unsafe_code)]
