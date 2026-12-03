//! FORL Flange (`forl-wire`, S0; BD-045):
//! process-boundary frames (`WorkRequest`, `CheckedReceipt`, `QualifiedOutcome`),
//! S0 `stack_lock_preflight`, `JobBudgetDecl` parity mirror, and `forl.receipt.v1`.
#![forbid(unsafe_code)]

mod budget;
mod frame;
mod receipt;

pub use budget::*;
pub use frame::*;
pub use receipt::*;
