//! Causal, seat-filtered observations for one simulated world.
//!
//! This is the pure timeline slice of BD-144. The trusted runner supplies
//! observations and separately published schedule notices. The timeline enforces
//! availability, recording cutoffs, world identity, channel access and freshness.
//! Noise, method-qualified laboratory models, truth capabilities, durable store
//! anchors and the complete PlantWorld are outside this slice.
//!
//! A timeline begins with an unsealed initial boundary. Queue the initial
//! records, then call ObservationTimeline::advance_to at or after the declared
//! start before reading. Each subsequent advance seals that instant: later
//! ingestion requires a recorded time strictly after the sealed cursor.
//! The runner queues Class-4 collected data and Class-5 releases before sealing
//! a boundary, and exposes snapshots to Class-8 wakes only after sealing.
//! Sealing is an explicit trusted-runner action, not a wall-clock comparison.
//!
//! Only the actor snapshot and the existing K-layer ChannelValue cross the
//! actor boundary. The timeline, record inputs and evaluator digest stay with
//! the trusted runner. Type privacy is not a process sandbox or a truth-capability
//! implementation; an untrusted agent must never receive this mutable service.
//! Private buffers deliberately implement neither Debug nor serialization:
//!
//! ```compile_fail,E0277
//! fn requires_debug<T: std::fmt::Debug>() {}
//! requires_debug::<forl_observe::ObservationTimeline>();
//! ```
//!
//! ```compile_fail,E0277
//! fn requires_debug<T: std::fmt::Debug>() {}
//! requires_debug::<forl_observe::ObservationRecord>();
//! ```
//!
//! ```compile_fail,E0277
//! fn requires_debug<T: std::fmt::Debug>() {}
//! requires_debug::<forl_observe::ScheduleNotice>();
//! ```
#![forbid(unsafe_code)]

mod error;
mod record;
mod timeline;

pub use error::{AdmissionError, ObserveError};
pub use record::{ChannelDefinition, FreshnessPolicy, ObservationRecord, ScheduleNotice};
pub use timeline::ObservationTimeline;

// These remain their existing S0/K types. The scheduled E dependency is the
// gym contract; no alternate channel value, stamp or knowledge type is created.
pub use forl_gym_contract::observation_types::{
    AccessClass, ActorSnapshot, AsOf, AxisStamp, ChannelId, ChannelValue, Digest32,
    Encoder, KnowledgeState, ObservationCitation, ObservationKey, QuadTemporalStamp,
    Rational, SeatId, SimTimeNs, TimeAxis, WorldId,
};
