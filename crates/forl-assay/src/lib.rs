//! Crude assays resolved at a declared decision time and cut onto physical TBP slots.
#![forbid(unsafe_code)]

pub mod compat;
pub mod d86;
pub mod simdist;
pub mod vacuum;
mod cut;
mod revision;

pub use cut::{AssayCut, AssayCutError, CutAllocation};
pub use revision::{
    AssayAmounts, AssayBook, AssayEvidence, AssayKnot, AssayLookupError, AssayRevision,
    AssayRevisionError, AssayRights, DerivedEvidenceError,
};
pub use forl_claim::EvidenceLane;
pub use forl_types::{
    AsOf, DependencyRef, Digest32, GradeToken, QuadTemporalStamp, ReferenceKind, SimTimeNs, TimeAxis,
};
