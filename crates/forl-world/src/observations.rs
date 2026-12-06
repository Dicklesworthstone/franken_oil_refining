//! Actor-safe reads at an accepted native physical boundary.
//!
//! This is a bounded BD-149.2 adapter to the BD-144 observation timeline. It
//! does not implement the full `ActorPort`: moves, authority, the sealed
//! `PlantWorld` and the out-of-process transport remain separate work.
//!
//! A trusted driver owns its timeline as ordinary isolated cloneable state.
//! Class-4 collection stages records; Class-5 publication seals the observation
//! cursor after collection. The scheduler then commits or discards this state
//! with the native physical interval and every event at that boundary.

use crate::scheduling::{OperationalDriver, OperationalSimulation};
use forl_gym_contract::observation_types::{AsOf, SeatId, SimTimeNs, TimeAxis};
use forl_observe::{ActorSnapshot, ObservationTimeline, ObserveError};

/// A trusted driver with an owned observation timeline.
///
/// The `OperationalDriver` clone contract also applies to every queued reading,
/// published notice and observation cursor. Its evaluator-only driver digest
/// must include `ObservationTimeline::evaluator_digest()`. Never include that
/// digest, native state/history hashes or queue hashes in an actor transcript:
/// they commit to information that the actor is not allowed to know.
///
/// Publish through the current physical boundary after its Class-4 collection
/// and before a Class-8 wake. A stop with no publication event may leave the
/// timeline behind; reads then refuse instead of publishing pending results
/// implicitly. The trusted runner authenticates the requested seat before
/// invoking this adapter. This trait does not authenticate callers.
pub trait ObservationDriver<'world>: OperationalDriver<'world> {
    fn observations(&self) -> &ObservationTimeline;
}

/// A public read error contains no hidden result, schedule or state digest.
#[derive(Debug)]
pub enum ObservationReadError {
    FutureDecision,
    UnalignedBoundary,
    InvalidTimeAxis,
    Observation(ObserveError),
}

impl std::fmt::Display for ObservationReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FutureDecision => f.write_str("decision time is after the accepted physical boundary"),
            Self::UnalignedBoundary => {
                f.write_str("observation publication is not aligned with the accepted physical boundary")
            }
            Self::InvalidTimeAxis => f.write_str("observation query is not on the simulation axis"),
            Self::Observation(error) => std::fmt::Display::fmt(error, f),
        }
    }
}

impl std::error::Error for ObservationReadError {}

impl<'world, D: ObservationDriver<'world>> OperationalSimulation<'world, D> {
    /// Return the permitted channels at the accepted physical time.
    ///
    /// This returns only an owned actor projection, with no reference to native
    /// inventories, driver state or the unreleased observation buffer.
    pub fn observe(&self, seat: &SeatId) -> Result<ActorSnapshot, ObservationReadError> {
        self.observe_as_of(seat, self.now())
    }

    /// Replay what was both available and recorded at a historical decision.
    ///
    /// Both cutoffs equal `at`: a later backfill cannot enter an earlier actor
    /// decision. Future requests refuse even when the driver has already queued
    /// the corresponding readings. No call advances or releases the timeline.
    pub fn observe_as_of(
        &self,
        seat: &SeatId,
        at: SimTimeNs,
    ) -> Result<ActorSnapshot, ObservationReadError> {
        if at > self.now() {
            return Err(ObservationReadError::FutureDecision);
        }
        let timeline = self.driver().observations();
        if timeline.now() != Some(self.now()) {
            return Err(ObservationReadError::UnalignedBoundary);
        }
        let query = AsOf::at(TimeAxis::Sim(timeline.world().clone()), at)
            .map_err(|_| ObservationReadError::InvalidTimeAxis)?;
        timeline
            .observe(seat, &query)
            .map_err(ObservationReadError::Observation)
    }
}
