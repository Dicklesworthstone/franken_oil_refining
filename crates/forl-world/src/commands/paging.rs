//! Actor-facing pages of a server-held Class-8 observation context.
//!
//! The logical wake id is public, not a credential. Every continuation request
//! is matched against the host-authenticated seat's latest issued context before
//! its cursor is interpreted. No page consults a live observation timeline.

use super::{CommandAccess, IssuedCommandAccess, NativeCommandRuntime};
use crate::decisions::{DecisionAdmissionError, WakeContext};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::canon::Canon;
use forl_gym_contract::observation_types::{Digest32, Encoder, SeatId, SimTimeNs};
use forl_gym_contract::{
    FrozenObservationPages, ObservationPage, ObservationPageError, ObservationPageLimits,
};
use forl_observe::ObservationTimeline;

/// The bounded view delivered to an external actor. The complete frozen
/// snapshot stays in `WakeContext` inside the trusted native host. This value
/// contains no evaluator head, private history or other seats' observations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActorWake {
    id: Digest32,
    role: String,
    first_page: ObservationPage,
    /// Made with the wake, whose fields nothing can change afterwards.
    digest: Digest32,
}

impl ActorWake {
    fn new(id: Digest32, role: String, first_page: ObservationPage) -> Self {
        let mut out = Encoder::new();
        out.field(id.as_bytes());
        out.field(role.as_bytes());
        first_page.delta().canon(&mut out);
        let digest = Digest32::of(
            "forl.native-command.actor-wake.provisional.v1",
            &out.into_bytes(),
        );
        Self { id, role, first_page, digest }
    }
    pub fn id(&self) -> Digest32 { self.id }
    pub fn seat(&self) -> &SeatId { self.first_page.seat() }
    pub fn role(&self) -> &str { &self.role }
    pub fn at(&self) -> SimTimeNs { self.first_page.query().available_through() }
    pub fn first_page(&self) -> &ObservationPage { &self.first_page }

    /// Only the metadata and first page actually delivered to this actor.
    /// Unread pages and the evaluator's complete cache are not committed here.
    pub fn digest(&self) -> Digest32 { self.digest }
}

/// Native host errors, not an authority decision or a public refusal catalogue.
/// Unknown seats, other seats' wakes, replaced wakes and uncached legacy wakes
/// deliberately share one error before any supplied cursor is inspected.
#[derive(Debug)]
pub enum WakeObservationError {
    Admission(DecisionAdmissionError),
    Page(ObservationPageError),
    InvalidWake,
    WorkStopped(Stop),
}

impl std::fmt::Display for WakeObservationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native wake observation stopped: {self:?}")
    }
}
impl std::error::Error for WakeObservationError {}

impl<C> NativeCommandRuntime<C> {
    /// Freeze the actual seat projection, prepare bounded complete-row pages,
    /// then publish the wake, access policy and cache together. A failed page
    /// bound, invalid projection or stopped meter leaves the previous issued
    /// context and permission intact. Meter expenditure is never rolled back.
    ///
    /// Work is charged once for admission, once per visible channel and once
    /// per prepared page. Each page copy is bounded by the admitted byte cap.
    /// The returned context is trusted host state; pass only `ActorWake` to an
    /// external callback. Mandatory owner notices use their separate inbox.
    pub fn issue_paged_wake_with_access(
        &mut self,
        timeline: &ObservationTimeline,
        seat: &SeatId,
        at: SimTimeNs,
        access: CommandAccess,
        limits: ObservationPageLimits,
        meter: &mut dyn WorkMeter,
    ) -> Result<(WakeContext, ActorWake), WakeObservationError> {
        meter.charge(WorkUnits(1)).map_err(WakeObservationError::WorkStopped)?;
        let mut decisions = self.decisions.clone();
        let context = decisions.issue_wake(timeline, seat, at)
            .map_err(WakeObservationError::Admission)?;
        let channels = context.snapshot().channels().len();
        if channels > limits.max_channels() {
            return Err(WakeObservationError::Page(ObservationPageError::ChannelLimit {
                actual: channels, limit: limits.max_channels(),
            }));
        }
        meter.charge(WorkUnits(channels as u64)).map_err(WakeObservationError::WorkStopped)?;
        let pages = FrozenObservationPages::new(context.snapshot().clone(), context.id(), limits)
            .map_err(WakeObservationError::Page)?;
        meter.charge(WorkUnits(pages.page_count() as u64))
            .map_err(WakeObservationError::WorkStopped)?;
        let first_page = pages.page(0).map_err(WakeObservationError::Page)?;
        let actor = ActorWake::new(context.id(), context.role().to_owned(), first_page);
        // No fallible operation remains. The registered seat was checked by
        // the staged coordinator, and this fixed map never adds a new owner.
        *self.access.get_mut(seat).expect("successfully issued wake has a registered seat") =
            Some(IssuedCommandAccess { wake: context.id(), access, pages: Some(pages) });
        self.decisions = decisions;
        Ok((context, actor))
    }

    /// Read one immutable page for an authenticated seat and its exact latest
    /// issued wake. Cursors are public row offsets, never credentials. Keeping
    /// this method read-only makes retries and host snapshots deterministic;
    /// reads spend work, but neither economic wake credits nor command slots.
    pub fn read_wake_page(
        &self,
        authenticated_seat: &SeatId,
        wake: Digest32,
        cursor: u64,
        meter: &mut dyn WorkMeter,
    ) -> Result<ObservationPage, WakeObservationError> {
        let issued = self.access.get(authenticated_seat).and_then(Option::as_ref)
            .filter(|issued| issued.wake == wake)
            .ok_or(WakeObservationError::InvalidWake)?;
        let pages = issued.pages.as_ref().ok_or(WakeObservationError::InvalidWake)?;
        meter.charge(WorkUnits(1)).map_err(WakeObservationError::WorkStopped)?;
        pages.page(cursor).map_err(WakeObservationError::Page)
    }
}
