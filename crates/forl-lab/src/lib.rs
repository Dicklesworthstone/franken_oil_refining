//! The virtual laboratory (`forl-lab`, K2, Gantry; §20.13, track A03, ADR-029; BD-354): what a named test method would
//! report for a sample, as a `Claim<MethodObservable>`.
//!
//! [`Laboratory`] does for every protocol what none may forget: the method has a row in the table, the sample is one that
//! the method is for, and the model's card holds for what it reads. A [`ProtocolModel`] only works out the number. Those of D5191,
//! D4737, D613 and D6890 are in [`protocol`] (BD-360).
#![forbid(unsafe_code)]

mod error;
mod lab;
mod method;
pub mod protocol;
mod receipt;

pub use error::LabError;
pub use lab::{
    Estimate, Inputs, Known, Knowns, LabModelCard, Laboratory, Part, ProtocolModel, Sample,
    VirtualLab,
};
pub use method::{AIR_SATURATED, Method, MethodRow, Methods};
pub use receipt::{PredictionReceipt, SealBook};
