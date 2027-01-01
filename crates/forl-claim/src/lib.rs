//! FORL Retain core (`forl-claim`, K0; BD-046, BD-047):
//! `Claim<T>`, `EvidenceFloor` antichains, distinct FE-23 `EvidenceLane` and `EventObservationClass`,
//! `ClaimState` / `KnowledgeState` projection, `TransferValidation`, and NL-1..8 no-laundering laws.
#![forbid(unsafe_code)]

mod claim;
mod entry;
mod evidence;
pub mod filtration;
mod no_launder;
mod state;
mod transfer;
mod value;
mod wire;

pub use claim::*;
pub use entry::*;
pub use evidence::*;
pub use no_launder::*;
pub use state::*;
pub use transfer::*;
pub use value::*;
pub use wire::*;

/// A [`Statement`] says how its value adds up, so whoever writes one needs this.
pub use forl_qty::Additivity;
