//! FORL Flange (`forl-wire`, S0; BD-045): the frames of every process boundary (`WorkRequest`, `CheckedReceipt`,
//! `QualifiedOutcome`), `forl.receipt.v1`, the S0 mirror of the job budget and `stack_lock_preflight`.
#![forbid(unsafe_code)]

mod budget;
mod codec;
mod error;
mod frame;
mod receipt;
mod wk0;

pub use budget::*;
pub use error::*;
pub use forl_types::{CanonicalRecord, HostScope, Verified};
pub use frame::*;
pub use receipt::*;
pub use wk0::*;
