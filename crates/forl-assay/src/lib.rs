//! Crude assays resolved at a declared decision time and cut onto physical TBP slots.
#![forbid(unsafe_code)]

pub mod characterize;
pub mod compat;
pub mod contaminants;
pub mod crude;
mod cut;
pub mod d1160;
pub mod d86;
pub mod heavy_end;
pub mod residue;
mod revision;
pub mod simdist;
pub mod vacuum;
pub mod viscosity;

pub use cut::{AssayCut, AssayCutError, CutAllocation};
pub use forl_claim::EvidenceLane;
pub use forl_types::{
    AsOf, DependencyRef, Digest32, GradeToken, QuadTemporalStamp, ReferenceKind, SimTimeNs,
    TimeAxis,
};
pub use revision::{
    AssayAmounts, AssayBook, AssayEvidence, AssayKnot, AssayLookupError, AssayRevision,
    AssayRevisionError, AssayRights, DerivedEvidenceError,
};
