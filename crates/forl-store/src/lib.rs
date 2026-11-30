//! `forl-store` (S1, Piperack). Plan §60.3: The append log, CAS, receipts (`forl.receipt.v1`), vintages, the migration lock (304 `freeze_without_ruling`), and the fsqlite projection.
//!
//! WK0 skeleton (BD-021): scaffolded, not implemented (plan §0.2). Content arrives with BD-029 onward; the crate's
//! charter, API, invariants and budget are in `CONTRACT.md`.
#![forbid(unsafe_code)]
