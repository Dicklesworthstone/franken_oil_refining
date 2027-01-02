//! Reconciliation: makes the meters of a site agree with each other, and says what they cannot tell.
//!
//! A mass balance that does not close has wrong meters behind it, and this crate finds the smallest correction, in units of each meter's own error, that closes it.
//! It tests whether a correction is larger than the error allows, and it refuses to blame one of two meters when the measurements fit both stories.
//!
//! Most of it is lifted from `fmine-recon`, the reconciliation engine of a sister project for mines. `PROVENANCE.md` names each file, and `registries/lifts.toml`
//! each change, which a test takes back.
//!
//! Determinism: the same bits on the same kind of processor.
#![forbid(unsafe_code)]

pub mod base;
pub mod bias;
pub mod bilinear;
pub mod budget;
pub mod certificate;
pub mod codes;
pub mod error;
pub mod flow_error;
pub mod graph;
pub mod gross_error;
pub mod identifiability;
mod ldlt;
pub mod linear;
pub mod reconciliation;
mod stats;

pub use budget::{Budget, SolveRecord};
pub use error::ReconError;
