//! FORL Retain core (`forl-claim`, K0; BD-046, BD-047, BD-049):
//! `Claim<T>`, `EvidenceFloor` antichains, distinct FE-23 `EvidenceLane` and `EventObservationClass`,
//! `ClaimState` / `KnowledgeState` projection, `TransferValidation`, NL-1..8 no-laundering laws, and forecasts
//! registered before their outcome. [`method`] says what a named test method reports (BD-354).
#![forbid(unsafe_code)]

mod claim;
mod entry;
mod evidence;
pub mod filtration;
mod forecast;
pub mod method;
mod no_launder;
mod rights;
mod state;
mod transfer;
mod value;
mod wire;

pub use claim::*;
pub use entry::*;
pub use evidence::*;
pub use forecast::*;
pub use method::*;
pub use no_launder::*;
pub use rights::*;
pub use state::*;
pub use transfer::*;
pub use value::*;
pub use wire::*;

/// A [`Statement`] says how its value adds up, so whoever writes one needs this.
pub use forl_qty::Additivity;
