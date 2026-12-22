//! Canonical types crossing the observation boundary (§24.4, BD-144).
//!
//! The observation engine and world consume these through the actor contract,
//! following their declared dependency edges. These are reexports of the
//! existing K/S0 definitions, not alternative time, value or access types.
//! No observation generation, release state or sealed buffer lives here.

pub use crate::{
    ActorSnapshot, ChannelId, ChannelRef, ChannelValue, FrozenObservationPages,
    ObservationCitation, ObservationKey, ObservationPage, ObservationPageError,
    ObservationPageLimits,
};
pub use forl_claim::KnowledgeState;
pub use forl_qty::Rational;
pub use forl_types::{
    AccessClass, AsOf, AxisStamp, Digest32, Encoder, QuadTemporalStamp, SeatId, SimDurationNs,
    SimTimeNs, StampError, TimeAxis, TimeRefusal, VintageId, WorldId,
};
