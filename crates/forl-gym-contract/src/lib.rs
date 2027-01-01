//! `forl-gym-contract` (K1, codename Shakedown): the single home of the actor contract between the trusted world and
//! untrusted agents (§34.7, §34.5, §24.4, §35.3–§35.7, §10.4; BD-140).
//!
//! - [`contract`]: the trusted `WorldRunner`, the actor-side `ActorPort` and `SeatAgent` traits, `ChannelValue`, and
//!   the move batch with its per-wake cap.
//! - [`policy`]: `StandingOrder(PolicyIr)` and its admission (§35.4 bounds, mandatory expiry and escalation, the
//!   registry's critical triggers, the exact satisfiability check over declared channel ranges) and the idempotent
//!   order book.
//! - [`battery`]: the `BatteryManifest` and its identity keys (FE-05): `DesignId` hashes the manifest without seed
//!   commitments, `BatteryId = H(DesignId ‖ commitments)`.
//! - [`gym`]: the gym types inventory (seats, moves, cards, authority, wakes, handoffs, slots, decision service).
//! - [`hazard`]: the law that a failure process draws by, as data (§25.6).
//! - [`ident`]: what an agent can find out about the world, and what it may claim to have learned (§24.7).
//!
//! Layering (§60.2, §60.3): FORL deps are exactly `forl-types`, `forl-qty` and `forl-claim`; no clock, RNG or IO.
//! This crate raises no refusal itself: admission and batch checks return typed reasons that `forl-gym` and
//! `forl-arena` (the registered raisers) map to 702, 711 and 715.
#![forbid(unsafe_code)]

pub mod battery;
pub mod canon;
pub mod contract;
mod feasible;
pub mod gym;
pub mod hazard;
pub mod ident;
pub mod observation_types;
pub mod observations;
pub mod policy;

pub use battery::*;
pub use contract::*;
/// The same `exp`, `ln` and `pow` on every machine.
pub use forl_qty::det;
/// The error of every method of `WorldRunner` and `ActorPort`, so that an implementer needs no second crate for it.
pub use forl_types::Refusal;
/// For whoever makes or reads the records of this crate and may depend on it alone (§60.3): the types in their signatures, and the errors and meters beside them.
pub use forl_types::{
    AxisId, AxisKey, C1Float, DesignId, EquipId, IndexError, ModeId, RefusalAdapterError,
    SimDurationNs, SimTimeNs, Stop, WorkMeter, WorkUnits, WorldIndex,
};
/// For records whose bytes a digest binds.
pub use forl_types::{CanonicalRecord, DecodeError, Decoder, Digest32, Encoder};
/// For the records that the layers above keep for as long as an episode runs.
pub use forl_types::{Fields, History, HistoryEntry, SharedMap};
pub use gym::*;
pub use hazard::*;
pub use ident::*;
pub use observations::{
    ActorSnapshot, FrozenObservationPages, ObservationCitation, ObservationKey, ObservationPage,
    ObservationPageError, ObservationPageLimits,
};
pub use policy::*;
