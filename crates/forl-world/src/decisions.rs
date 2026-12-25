//! Checked native decisions from a frozen, server-held observation context.
//!
//! This bounded BD-149.2 / BD-159.2 slice runs one native operation per Class-9
//! event. It does not implement AgentMove, ActorPort, authority grants, season
//! scoring or the asynchronous decision service. The host authenticates seats,
//! issues every wake before applying moves, and supplies a trusted adapter.
//! Only the owned snapshot and safe DecisionOutcome are actor-visible.
//!
//! A seat has at most one outstanding wake/batch. Each batch is bounded by its
//! registered cap; citations and derived resource claims have fixed caps.
//! An issued wake pins both time cutoffs and the exact citations in its snapshot.
//! Older revisions not present in that snapshot are deliberately outside this
//! interface, even if another historical read could legitimately retrieve them.
//!
//! Ordinary refusals consume just their move. A failed adapter attempt cannot
//! leave physical or control mutations behind. Fatal errors and stopped work
//! propagate to the native scheduler, whose candidate boundary rolls back all
//! of its preceding events. Work already charged is never refunded.

use crate::orders::OrderRefusal;
use crate::scheduling::{OperationalEffect, PhysicalSnapshot};
use crate::OperationalState;
use forl_clock::{
    EventKey, PriorityClass, PriorityOrder, ScheduledEvent, StableId, WithinClass,
};
use forl_flowsheet::network::{Stop, WorkMeter, WorkUnits};
use forl_gym_contract::observation_types::{
    ActorSnapshot, AsOf, Digest32, Encoder, ObservationCitation, SeatId, SimTimeNs,
    TimeAxis, WorldId,
};
use forl_observe::{ObservationTimeline, ObserveError};
use std::collections::BTreeMap;

mod rounds;
pub use rounds::{DecisionBatch, DecisionRoundError, MAX_ROUND_SEATS};

/// Fixed bounds on one admitted move, independent of the seat's batch cap.
pub const MAX_CITATIONS_PER_MOVE: usize = 64;
pub const MAX_CLAIMS_PER_MOVE: usize = 64;

/// Trusted command implementations must bind every immutable submitted field.
/// The digest must not include private physical state, evaluator hashes or time
/// sampled during the call. Clones must isolate all mutable state.
pub trait DecisionAction: Clone {
    fn digest(&self) -> Digest32;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionSeat {
    pub seat: SeatId,
    pub role: String,
    pub max_moves_per_wake: u8,
}

/// A command and the exact observations its author cites. Resource claims are
/// intentionally absent: only the trusted adapter can derive them.
#[derive(Clone)]
pub struct DecisionRequest<A> {
    pub action: A,
    pub citations: Vec<ObservationCitation>,
}

/// Server-held context, produced only by querying the trusted timeline.
/// Its id names only the public logical occurrence (world, seat, wake tick),
/// never the seat's private snapshot. It is not a bearer credential or grant.
#[derive(Clone)]
pub struct WakeContext {
    id: Digest32,
    role: String,
    snapshot: ActorSnapshot,
}

impl WakeContext {
    pub fn id(&self) -> Digest32 { self.id }
    pub fn seat(&self) -> &SeatId { self.snapshot.seat() }
    pub fn at(&self) -> SimTimeNs { self.snapshot.query().available_through() }
    pub fn snapshot(&self) -> &ActorSnapshot { &self.snapshot }
    pub fn role(&self) -> &str { &self.role }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoveIdentity {
    pub wake: Digest32,
    pub seat: SeatId,
    pub index: u32,
}

impl MoveIdentity {
    fn encode(&self, out: &mut Encoder) {
        let Self { wake, seat, index } = self;
        out.field(wake.as_bytes());
        out.field(seat.as_str().as_bytes());
        out.field(&index.to_le_bytes());
    }
}

/// An immutable queued request. The host may wrap this payload in its event
/// enum, preserving the returned EventKey and WithinClass unchanged.
#[derive(Clone)]
pub struct QueuedDecision<A> {
    identity: MoveIdentity,
    world: WorldId,
    role: String,
    wake_at: SimTimeNs,
    apply_at: SimTimeNs,
    action: A,
    citations: Vec<ObservationCitation>,
    snapshot_digest: Digest32,
    request_digest: Digest32,
    digest: Digest32,
}

impl<A> QueuedDecision<A> {
    pub fn identity(&self) -> &MoveIdentity { &self.identity }
    pub fn action(&self) -> &A { &self.action }
    pub fn apply_at(&self) -> SimTimeNs { self.apply_at }
    pub fn wake_at(&self) -> SimTimeNs { self.wake_at }
    pub fn citations(&self) -> &[ObservationCitation] { &self.citations }
    /// Binds only this author's submitted fields and logical wake metadata.
    pub fn request_digest(&self) -> Digest32 { self.request_digest }
    /// Trusted queue identity; includes the frozen snapshot commitment.
    pub fn digest(&self) -> Digest32 { self.digest }

    fn event_id(&self) -> StableId {
        StableId::logical(
            "forl.native-decision.event.v1",
            &[
                self.world.as_str().as_bytes(),
                self.identity.wake.as_bytes(),
                self.identity.seat.as_str().as_bytes(),
                &self.identity.index.to_le_bytes(),
                &self.apply_at.0.to_le_bytes(),
            ],
        )
    }
}

impl<A: DecisionAction> QueuedDecision<A> {
    fn recomputed_request_digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.world.as_str().as_bytes());
        self.identity.encode(&mut out);
        out.field(self.role.as_bytes());
        out.field(&self.wake_at.0.to_le_bytes());
        out.field(&self.apply_at.0.to_le_bytes());
        out.field(self.action.digest().as_bytes());
        for citation in &self.citations {
            let mut row = Encoder::new();
            row.field(citation.channel.as_str().as_bytes());
            row.field(&citation.key.sample.to_le_bytes());
            row.field(&citation.key.revision.to_le_bytes());
            row.field(citation.digest.as_bytes());
            out.field(&row.into_bytes());
        }
        Digest32::of("forl.native-decision.request.provisional.v1", &out.into_bytes())
    }

    fn recomputed_digest(&self) -> Digest32 {
        let mut out = Encoder::new();
        out.field(self.recomputed_request_digest().as_bytes());
        out.field(self.snapshot_digest.as_bytes());
        Digest32::of("forl.native-decision.queued.provisional.v1", &out.into_bytes())
    }
}

/// A trusted adapter's logical tank, unit or budget claim. This is not an actor
/// assertion or a physical-state digest. Equal resources must use equal keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ResourceClaim(pub Digest32);

impl ResourceClaim {
    pub fn named(namespace: &str, name: &str) -> Self {
        let mut out = Encoder::new();
        out.field(namespace.as_bytes());
        out.field(name.as_bytes());
        Self(Digest32::of("forl.native-decision.resource.v1", &out.into_bytes()))
    }
}

/// Sanitized ordinary outcomes. In particular, the conflict reveals the winning
/// move and tick, never resource contents, native receipts or hidden state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionRefusal {
    PrecheckFailed,
    InvalidCitation,
    AccessDenied,
    /// An ordinary command cannot use a mandatory-only wake after the
    /// configured economic attention budget has been exhausted.
    WakeBudgetExhausted,
    /// Only a real requirement check in the supplied trusted adapter may use
    /// this variant. The coordinator does not itself implement those checks.
    HardRequirementBreach,
    /// Preserve the canonical order admission code, subcase and exit status
    /// when an order operation shares this coordinator's Class-9 batch.
    StandingOrder(OrderRefusal),
    SameTickConflict { winner: MoveIdentity, at: SimTimeNs },
}

impl DecisionRefusal {
    pub const fn code(&self) -> u16 {
        match self {
            Self::InvalidCitation => 510,
            Self::AccessDenied => 703,
            Self::HardRequirementBreach => 704,
            Self::WakeBudgetExhausted => 710,
            Self::StandingOrder(refusal) => refusal.code,
            Self::PrecheckFailed | Self::SameTickConflict { .. } => 702,
        }
    }
    pub const fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::InvalidCitation => Some("observation"),
            Self::SameTickConflict { .. } => Some("same_tick_conflict"),
            Self::StandingOrder(refusal) => refusal.subcase,
            _ => None,
        }
    }
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::PrecheckFailed => 2,
            Self::InvalidCitation => 3,
            Self::WakeBudgetExhausted => 4,
            Self::SameTickConflict { .. } => 6,
            Self::AccessDenied | Self::HardRequirementBreach => 7,
            Self::StandingOrder(refusal) => refusal.exit,
        }
    }

    fn encode(&self, out: &mut Encoder) {
        out.field(&self.code().to_le_bytes());
        out.field(self.subcase().unwrap_or("").as_bytes());
        out.field(&[self.exit_code()]);
        if let Self::SameTickConflict { winner, at } = self {
            winner.encode(out);
            out.field(&at.0.to_le_bytes());
        }
    }
}

/// Public acknowledgement. Its digest binds only delivered context identity,
/// seat, batch index, submitted request, apply tick and sanitized result. It
/// excludes native hashes and any uncited private observation in the snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionOutcome {
    identity: MoveIdentity,
    request_digest: Digest32,
    at: SimTimeNs,
    refusal: Option<DecisionRefusal>,
}

impl DecisionOutcome {
    pub fn identity(&self) -> &MoveIdentity { &self.identity }
    pub fn request_digest(&self) -> Digest32 { self.request_digest }
    pub fn at(&self) -> SimTimeNs { self.at }
    pub fn refusal(&self) -> Option<&DecisionRefusal> { self.refusal.as_ref() }
    pub fn is_applied(&self) -> bool { self.refusal.is_none() }
    pub fn digest(&self) -> Digest32 {
        let Self { identity, request_digest, at, refusal } = self;
        let mut out = Encoder::new();
        identity.encode(&mut out);
        out.field(request_digest.as_bytes());
        out.field(&at.0.to_le_bytes());
        match refusal {
            None => out.field(&[0]),
            Some(refusal) => {
                out.field(&[1]);
                refusal.encode(&mut out);
            }
        }
        Digest32::of("forl.native-decision.outcome.provisional.v1", &out.into_bytes())
    }
}

/// The effect is trusted evaluator evidence. Return only outcome to the actor.
pub struct DecisionExecution {
    pub effect: OperationalEffect,
    pub outcome: DecisionOutcome,
}

#[derive(Debug)]
pub enum MoveFailure<E> {
    Refused(DecisionRefusal),
    Stopped(Stop),
    Fatal(E),
}

/// Trusted translation from a submitted command to one native transaction.
/// Clone must deeply isolate mutable control state. Neither method may perform
/// external effects, share mutable cells, sample wall time or emit actor output.
/// claims must cover every resource apply can alter, including control-only
/// changes. The adapter owns real authority, envelope and feasibility checks.
/// Work goes through the supplied meter, including failed attempts.
pub trait DecisionAdapter<'world, A>: Clone {
    type Error;
    /// Evaluator-only identity binding all mutable control state.
    fn digest(&self) -> Digest32;
    fn claims(
        &self,
        state: &OperationalState<'world>,
        wake: &WakeContext,
        action: &A,
        meter: &mut dyn WorkMeter,
    ) -> Result<Vec<ResourceClaim>, MoveFailure<Self::Error>>;
    fn apply(
        &mut self,
        state: &mut OperationalState<'world>,
        wake: &WakeContext,
        action: &A,
        meter: &mut dyn WorkMeter,
    ) -> Result<OperationalEffect, MoveFailure<Self::Error>>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DecisionAdmissionError {
    DuplicateSeat,
    UnknownSeat,
    UnknownRole,
    InvalidSeatPolicy,
    TimeBeforeCursor,
    BoundaryNotReleased,
    EarlierMovesPending,
    PhaseClosed,
    WakeOutstanding,
    WakeAlreadyIssued,
    InvalidWake,
    WakeAlreadySubmitted,
    EmptyBatch,
    BatchOverCap { moves: usize, cap: u8 },
    CitationLimitExceeded,
    ApplyBeforeWake,
    BeforeAppliedOrder,
    Observation(ObserveError),
}

impl DecisionAdmissionError {
    pub fn code(&self) -> u16 {
        match self {
            Self::Observation(error) => error.code(),
            Self::UnknownRole => 944,
            _ => 702,
        }
    }
    pub fn subcase(&self) -> Option<&'static str> {
        match self {
            Self::BatchOverCap { .. } => Some("move_batch_over_cap"),
            Self::Observation(error) => error.subcase(),
            _ => None,
        }
    }
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Observation(error) => error.exit_code(),
            Self::UnknownRole => 3,
            _ => 2,
        }
    }
}

impl std::fmt::Display for DecisionAdmissionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native decision admission refused: {self:?}")
    }
}
impl std::error::Error for DecisionAdmissionError {}

/// Fatal coordinator/adapter failures are evaluator-only. The native driver
/// must propagate them, causing the scheduler to discard its candidate boundary.
#[derive(Debug)]
pub enum DecisionError<E> {
    WrongWorld,
    UnalignedBoundary,
    InvalidEvent,
    OrderViolation,
    OutstandingWake,
    InvalidEffect,
    MissingClaims,
    ClaimLimitExceeded,
    WorkStopped(Stop),
    Adapter(E),
}

impl<E: std::fmt::Debug> std::fmt::Display for DecisionError<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "native decision execution stopped: {self:?}")
    }
}
impl<E: std::fmt::Debug> std::error::Error for DecisionError<E> {}

type OrderKey = (SimTimeNs, u32, SeatId, u32);

#[derive(Clone)]
struct WakeState {
    context: WakeContext,
    submitted: bool,
    remaining: u32,
    /// Moves admitted one at a time by `queue_move`; zero for a wake answered by a batch.
    singles: u32,
}
#[derive(Clone)]
struct SeatState {
    policy: DecisionSeat,
    rank: u32,
    wake: Option<WakeState>,
}
#[derive(Clone)]
struct Pending {
    identity: MoveIdentity,
    digest: Digest32,
}
#[derive(Clone)]
struct ClaimOwner {
    order: OrderKey,
    identity: MoveIdentity,
}

/// Trusted, bounded decision state. Keep this inside the native driver's clone
/// and bind evaluator_digest in that driver's evaluator-only digest. It has no
/// mutable escape, Debug or serialization implementation.
#[derive(Clone)]
pub struct DecisionCoordinator {
    world: WorldId,
    start: SimTimeNs,
    cursor: SimTimeNs,
    priority: PriorityOrder,
    seats: BTreeMap<SeatId, SeatState>,
    pending: BTreeMap<OrderKey, Pending>,
    claims: BTreeMap<ResourceClaim, ClaimOwner>,
    watermark: Option<OrderKey>,
    history: Digest32,
}

impl DecisionCoordinator {
    pub fn new(
        world: WorldId,
        start: SimTimeNs,
        priority: PriorityOrder,
        seats: Vec<DecisionSeat>,
    ) -> Result<Self, DecisionAdmissionError> {
        let mut admitted = BTreeMap::new();
        for policy in seats {
            if policy.max_moves_per_wake == 0 {
                return Err(DecisionAdmissionError::InvalidSeatPolicy);
            }
            let rank = priority.role_rank(&policy.role)
                .map_err(|_| DecisionAdmissionError::UnknownRole)?;
            let seat = policy.seat.clone();
            if admitted.insert(seat, SeatState { policy, rank, wake: None }).is_some() {
                return Err(DecisionAdmissionError::DuplicateSeat);
            }
        }
        let mut out = Encoder::new();
        out.field(world.as_str().as_bytes());
        out.field(&start.0.to_le_bytes());
        out.field(priority.digest().as_bytes());
        Ok(Self {
            world,
            start,
            cursor: start,
            priority,
            seats: admitted,
            pending: BTreeMap::new(),
            claims: BTreeMap::new(),
            watermark: None,
            history: Digest32::of("forl.native-decision.genesis.v1", &out.into_bytes()),
        })
    }

    /// Query and freeze the actual delivered projection. A caller-supplied
    /// ActorSnapshot is never accepted as proof of what this seat observed.
    pub fn issue_wake(
        &mut self,
        timeline: &ObservationTimeline,
        seat: &SeatId,
        at: SimTimeNs,
    ) -> Result<WakeContext, DecisionAdmissionError> {
        if timeline.world() != &self.world {
            return Err(DecisionAdmissionError::Observation(ObserveError::WrongWorld));
        }
        if at < self.cursor {
            return Err(DecisionAdmissionError::TimeBeforeCursor);
        }
        if timeline.now() != Some(at) {
            return Err(DecisionAdmissionError::BoundaryNotReleased);
        }
        if self.pending.first_key_value().is_some_and(|(key, _)| key.0 < at) {
            return Err(DecisionAdmissionError::EarlierMovesPending);
        }
        if at == self.cursor && self.watermark.is_some() {
            return Err(DecisionAdmissionError::PhaseClosed);
        }
        if self.seats.values().any(|s| s.wake.as_ref().is_some_and(|w|
            !w.submitted && w.context.at() < at
        )) {
            return Err(DecisionAdmissionError::WakeOutstanding);
        }
        let registered = self.seats.get(seat).ok_or(DecisionAdmissionError::UnknownSeat)?;
        if let Some(wake) = &registered.wake {
            if !wake.submitted || wake.remaining != 0 {
                return Err(DecisionAdmissionError::WakeOutstanding);
            }
            if at <= wake.context.at() {
                return Err(DecisionAdmissionError::WakeAlreadyIssued);
            }
        }
        let query = AsOf::at(TimeAxis::Sim(self.world.clone()), at)
            .map_err(|_| DecisionAdmissionError::BoundaryNotReleased)?;
        let snapshot = timeline.observe(seat, &query)
            .map_err(DecisionAdmissionError::Observation)?;
        let mut occurrence = Encoder::new();
        occurrence.field(self.world.as_str().as_bytes());
        occurrence.field(seat.as_str().as_bytes());
        occurrence.field(&at.0.to_le_bytes());
        let context = WakeContext {
            id: Digest32::of("forl.native-decision.wake.v1", &occurrence.into_bytes()),
            role: registered.policy.role.clone(),
            snapshot,
        };
        self.move_cursor(at);
        self.seats.get_mut(seat).expect("registered seat checked above").wake = Some(WakeState {
            context: context.clone(),
            submitted: false,
            remaining: 0,
            singles: 0,
        });
        Ok(context)
    }

    /// Admit the whole bounded batch before publishing any queued move.
    /// The seat argument is authenticated by the host, never taken from an
    /// actor-authored role or resource-claim field. Explicit no-op actions can
    /// represent abstention; empty batches are refused.
    pub fn queue_batch<A: DecisionAction>(
        &mut self,
        seat: &SeatId,
        wake_id: Digest32,
        apply_at: SimTimeNs,
        requests: Vec<DecisionRequest<A>>,
    ) -> Result<Vec<ScheduledEvent<QueuedDecision<A>>>, DecisionAdmissionError> {
        let registered = self.seats.get(seat).ok_or(DecisionAdmissionError::UnknownSeat)?;
        let wake = registered.wake.as_ref().ok_or(DecisionAdmissionError::InvalidWake)?;
        if wake.context.id() != wake_id {
            return Err(DecisionAdmissionError::InvalidWake);
        }
        if wake.submitted {
            return Err(DecisionAdmissionError::WakeAlreadySubmitted);
        }
        if apply_at < wake.context.at() {
            return Err(DecisionAdmissionError::ApplyBeforeWake);
        }
        if apply_at < self.cursor {
            return Err(DecisionAdmissionError::TimeBeforeCursor);
        }
        if requests.is_empty() {
            return Err(DecisionAdmissionError::EmptyBatch);
        }
        let cap = registered.policy.max_moves_per_wake;
        if requests.len() > usize::from(cap) {
            return Err(DecisionAdmissionError::BatchOverCap { moves: requests.len(), cap });
        }
        if requests.iter().any(|r| r.citations.len() > MAX_CITATIONS_PER_MOVE) {
            return Err(DecisionAdmissionError::CitationLimitExceeded);
        }
        let count = requests.len() as u32; // bounded by u8 above
        let mut additions = Vec::with_capacity(requests.len());
        let mut events = Vec::with_capacity(requests.len());
        for (index, request) in requests.into_iter().enumerate() {
            let (order, pending, event) =
                self.admit_move(registered, wake, apply_at, index as u32, request)?;
            additions.push((order, pending));
            events.push(event);
        }
        for (order, pending) in additions {
            self.pending.insert(order, pending);
        }
        let wake = self.seats.get_mut(seat).and_then(|s| s.wake.as_mut())
            .expect("registered wake checked above");
        wake.submitted = true;
        wake.remaining = count;
        Ok(events)
    }

    /// Admit the next move of an issued wake, to be applied at the wake's own
    /// time, for a harness that answers move by move. A move that would sort
    /// before one already applied is refused, and so is a move while a seat
    /// that sorts earlier has not answered. The harness runs Class 9 before
    /// the next call. `queue_batch` cannot follow for the same wake.
    ///
    /// The frozen snapshots keep simultaneity: a later seat still sees nothing
    /// of an earlier seat's move.
    pub fn queue_move<A: DecisionAction>(
        &mut self,
        seat: &SeatId,
        wake_id: Digest32,
        request: DecisionRequest<A>,
    ) -> Result<ScheduledEvent<QueuedDecision<A>>, DecisionAdmissionError> {
        let registered = self.seats.get(seat).ok_or(DecisionAdmissionError::UnknownSeat)?;
        let wake = registered.wake.as_ref().ok_or(DecisionAdmissionError::InvalidWake)?;
        if wake.context.id() != wake_id {
            return Err(DecisionAdmissionError::InvalidWake);
        }
        if wake.submitted && wake.singles == 0 {
            return Err(DecisionAdmissionError::WakeAlreadySubmitted);
        }
        let at = wake.context.at();
        if at < self.cursor {
            return Err(DecisionAdmissionError::TimeBeforeCursor);
        }
        if !self.pending.is_empty() {
            return Err(DecisionAdmissionError::EarlierMovesPending);
        }
        let cap = registered.policy.max_moves_per_wake;
        if wake.singles >= u32::from(cap) {
            return Err(DecisionAdmissionError::BatchOverCap { moves: usize::from(cap) + 1, cap });
        }
        if request.citations.len() > MAX_CITATIONS_PER_MOVE {
            return Err(DecisionAdmissionError::CitationLimitExceeded);
        }
        if self.unanswered_before(at, registered.rank, seat) {
            return Err(DecisionAdmissionError::WakeOutstanding);
        }
        let (order, pending, event) = self.admit_move(registered, wake, at, wake.singles, request)?;
        self.pending.insert(order, pending);
        let wake = self.seats.get_mut(seat).and_then(|s| s.wake.as_mut())
            .expect("registered wake checked above");
        wake.submitted = true;
        wake.remaining = 1;
        wake.singles += 1;
        Ok(event)
    }

    /// Whether a wake that sorts before (at, rank, seat) has no answer yet.
    fn unanswered_before(&self, at: SimTimeNs, rank: u32, seat: &SeatId) -> bool {
        self.seats.iter().any(|(id, other)| other.wake.as_ref().is_some_and(|wake|
            !wake.submitted && (wake.context.at(), other.rank, id) < (at, rank, seat)
        ))
    }

    fn admit_move<A: DecisionAction>(
        &self, registered: &SeatState, wake: &WakeState, apply_at: SimTimeNs, index: u32,
        request: DecisionRequest<A>,
    ) -> Result<(OrderKey, Pending, ScheduledEvent<QueuedDecision<A>>), DecisionAdmissionError> {
        let seat = &registered.policy.seat;
        let order = (apply_at, registered.rank, seat.clone(), index);
        if self.watermark.as_ref().is_some_and(|last| order <= *last)
            || self.pending.contains_key(&order)
        {
            return Err(DecisionAdmissionError::BeforeAppliedOrder);
        }
        let mut citations = request.citations;
        citations.sort_by(|a, b| a.channel.cmp(&b.channel)
            .then_with(|| a.key.cmp(&b.key)).then_with(|| a.digest.cmp(&b.digest)));
        citations.dedup();
        let mut decision = QueuedDecision {
            identity: MoveIdentity { wake: wake.context.id(), seat: seat.clone(), index },
            world: self.world.clone(),
            role: registered.policy.role.clone(),
            wake_at: wake.context.at(),
            apply_at,
            action: request.action,
            citations,
            snapshot_digest: wake.context.snapshot.digest(),
            request_digest: Digest32::of("forl.native-decision.unset.v1", &[]),
            digest: Digest32::of("forl.native-decision.unset.v1", &[]),
        };
        decision.request_digest = decision.recomputed_request_digest();
        decision.digest = decision.recomputed_digest();
        let pending = Pending { identity: decision.identity.clone(), digest: decision.digest };
        let event = ScheduledEvent::new(
            EventKey { t: apply_at, class: PriorityClass::ApplyMove, id: decision.event_id() },
            WithinClass::ApplyMove {
                role: decision.role.clone(), seat: seat.clone(), move_index: index,
            },
            decision.digest,
            decision,
        );
        Ok((order, pending, event))
    }

    /// Execute one scheduler-selected Class-9 move. A normal refusal is an
    /// Observation effect with unchanged native state; an accepted command
    /// carries exactly its real native receipt. The existing scheduler then
    /// validates and publishes that effect with the rest of its boundary.
    #[allow(
        clippy::too_many_arguments,
        reason = "each argument is a separate declared input of the operation"
    )]
    pub fn execute<'world, A, D>(
        &mut self,
        state: &mut OperationalState<'world>,
        timeline: &ObservationTimeline,
        key: EventKey,
        within: &WithinClass,
        decision: &QueuedDecision<A>,
        adapter: &mut D,
        meter: &mut dyn WorkMeter,
    ) -> Result<DecisionExecution, DecisionError<D::Error>>
    where
        A: DecisionAction,
        D: DecisionAdapter<'world, A>,
    {
        if timeline.world() != &self.world || decision.world != self.world {
            return Err(DecisionError::WrongWorld);
        }
        if state.now() != decision.apply_at || key.t != state.now()
            || timeline.now() != Some(state.now()) || key.t < self.cursor
        {
            return Err(DecisionError::UnalignedBoundary);
        }
        let registered = self.seats.get(&decision.identity.seat)
            .ok_or(DecisionError::InvalidEvent)?;
        let expected_within = WithinClass::ApplyMove {
            role: registered.policy.role.clone(),
            seat: decision.identity.seat.clone(),
            move_index: decision.identity.index,
        };
        if key.class != PriorityClass::ApplyMove || key.id != decision.event_id()
            || within != &expected_within || decision.role != registered.policy.role
            || decision.request_digest != decision.recomputed_request_digest()
            || decision.digest != decision.recomputed_digest()
        {
            return Err(DecisionError::InvalidEvent);
        }
        let order = (key.t, registered.rank, decision.identity.seat.clone(), decision.identity.index);
        let Some((first, pending)) = self.pending.first_key_value() else {
            return Err(DecisionError::OrderViolation);
        };
        if first != &order || pending.identity != decision.identity || pending.digest != decision.digest {
            return Err(DecisionError::OrderViolation);
        }
        let wake = registered.wake.as_ref().ok_or(DecisionError::InvalidEvent)?;
        // A batch waits for every seat. A single move waits for the seats that
        // sort before it; one of those can no longer move once it has applied.
        let outstanding = if wake.singles == 0 {
            self.seats.values().any(|s| s.wake.as_ref().is_some_and(|w|
                !w.submitted && w.context.at() <= key.t
            ))
        } else {
            self.unanswered_before(key.t, registered.rank, &decision.identity.seat)
        };
        if outstanding {
            return Err(DecisionError::OutstandingWake);
        }
        if !wake.submitted || wake.remaining == 0 || wake.context.id() != decision.identity.wake
            || wake.context.at() != decision.wake_at
            || wake.context.snapshot.digest() != decision.snapshot_digest
        {
            return Err(DecisionError::InvalidEvent);
        }
        let context = wake.context.clone();
        meter.charge(WorkUnits(1)).map_err(DecisionError::WorkStopped)?;
        for citation in &decision.citations {
            meter.charge(WorkUnits(1)).map_err(DecisionError::WorkStopped)?;
            if !context.snapshot.citations().contains(citation)
                || timeline.check_citation(context.seat(), citation, context.snapshot.query()).is_err()
            {
                return Ok(self.refuse(order, decision, DecisionRefusal::InvalidCitation));
            }
        }

        let before = PhysicalSnapshot::of(state);
        let adapter_before = adapter.digest();
        let mut candidate_state = state.clone();
        let mut candidate_adapter = adapter.clone();
        let mut claims = match candidate_adapter.claims(
            &candidate_state, &context, &decision.action, meter,
        ) {
            Ok(claims) => claims,
            Err(MoveFailure::Refused(refusal)) => return Ok(self.refuse(order, decision, refusal)),
            Err(MoveFailure::Stopped(stop)) => return Err(DecisionError::WorkStopped(stop)),
            Err(MoveFailure::Fatal(error)) => return Err(DecisionError::Adapter(error)),
        };
        if claims.len() > MAX_CLAIMS_PER_MOVE {
            return Err(DecisionError::ClaimLimitExceeded);
        }
        meter.charge(WorkUnits(claims.len() as u64)).map_err(DecisionError::WorkStopped)?;
        claims.sort();
        claims.dedup();
        if key.t == self.cursor {
            let winner = claims.iter().filter_map(|claim| self.claims.get(claim))
                .min_by(|a, b| a.order.cmp(&b.order));
            if let Some(winner) = winner {
                let refusal = DecisionRefusal::SameTickConflict {
                    winner: winner.identity.clone(), at: key.t,
                };
                return Ok(self.refuse(order, decision, refusal));
            }
        }
        let effect = match candidate_adapter.apply(
            &mut candidate_state, &context, &decision.action, meter,
        ) {
            Ok(effect) => effect,
            Err(MoveFailure::Refused(refusal)) => return Ok(self.refuse(order, decision, refusal)),
            Err(MoveFailure::Stopped(stop)) => return Err(DecisionError::WorkStopped(stop)),
            Err(MoveFailure::Fatal(error)) => return Err(DecisionError::Adapter(error)),
        };
        // A period close belongs to Class 0, never this Class-9 path.
        if matches!(&effect, OperationalEffect::PeriodClose(_))
            || !effect.validates(before, &candidate_state)
        {
            return Err(DecisionError::InvalidEffect);
        }
        if claims.is_empty() && (candidate_state.digest() != before.state
            || candidate_state.head() != before.head || candidate_adapter.digest() != adapter_before)
        {
            return Err(DecisionError::MissingClaims);
        }
        let outcome = DecisionOutcome {
            identity: decision.identity.clone(), request_digest: decision.request_digest,
            at: key.t, refusal: None,
        };
        let effect_digest = effect.digest();
        // Every fallible operation has completed before publishing this move.
        *state = candidate_state;
        *adapter = candidate_adapter;
        self.finish(order, decision.digest, &outcome, effect_digest, &claims);
        Ok(DecisionExecution { effect, outcome })
    }

    fn refuse<A>(
        &mut self, order: OrderKey, decision: &QueuedDecision<A>, refusal: DecisionRefusal,
    ) -> DecisionExecution {
        let outcome = DecisionOutcome {
            identity: decision.identity.clone(), request_digest: decision.request_digest,
            at: decision.apply_at, refusal: Some(refusal),
        };
        let digest = outcome.digest();
        self.finish(order, decision.digest, &outcome, digest, &[]);
        DecisionExecution { effect: OperationalEffect::Observation(digest), outcome }
    }

    fn finish(
        &mut self,
        order: OrderKey,
        request: Digest32,
        outcome: &DecisionOutcome,
        effect: Digest32,
        claims: &[ResourceClaim],
    ) {
        self.move_cursor(order.0);
        self.pending.remove(&order);
        for claim in claims {
            self.claims.insert(*claim, ClaimOwner {
                order: order.clone(), identity: outcome.identity.clone(),
            });
        }
        self.watermark = Some(order);
        let wake = self.seats.get_mut(&outcome.identity.seat).and_then(|s| s.wake.as_mut())
            .expect("executed move has a registered wake");
        wake.remaining -= 1;
        let mut out = Encoder::new();
        out.field(self.history.as_bytes());
        out.field(request.as_bytes());
        out.field(outcome.digest().as_bytes());
        out.field(effect.as_bytes());
        self.history = Digest32::of("forl.native-decision.history.v1", &out.into_bytes());
    }

    fn move_cursor(&mut self, at: SimTimeNs) {
        if at > self.cursor {
            self.cursor = at;
            self.claims.clear();
            self.watermark = None;
        }
    }

    /// Trusted checkpoint only. It binds outstanding requests and native effect
    /// history and must never be included in actor output or public receipts.
    pub fn evaluator_digest(&self) -> Digest32 {
        // A new field does not compile until it is named here (RC-28).
        let Self { world, start, cursor, priority, seats: known, pending: waiting, claims: taken, watermark, history } = self;
        let mut out = Encoder::new();
        out.field(world.as_str().as_bytes());
        out.field(&start.0.to_le_bytes());
        out.field(&cursor.0.to_le_bytes());
        out.field(priority.digest().as_bytes());
        out.field(history.as_bytes());
        let mut seats = Encoder::new();
        for (id, state) in known {
            // The key says the policy's seat.
            let SeatState { policy: DecisionSeat { seat: _, role, max_moves_per_wake }, rank, wake } = state;
            let mut row = Encoder::new();
            row.field(id.as_str().as_bytes());
            row.field(role.as_bytes());
            row.field(&rank.to_le_bytes());
            row.field(&[*max_moves_per_wake]);
            match wake {
                None => row.field(&[0]),
                // The role is the policy's.
                Some(WakeState { context: WakeContext { id, role: _, snapshot }, submitted, remaining, singles }) => {
                    row.field(&[1]);
                    row.field(id.as_bytes());
                    row.field(&snapshot.encode());
                    row.field(&[u8::from(*submitted)]);
                    row.field(&remaining.to_le_bytes());
                    if *singles > 0 {
                        row.field(&singles.to_le_bytes());
                    }
                }
            }
            seats.field(&row.into_bytes());
        }
        out.field(&seats.into_bytes());
        let mut pending = Encoder::new();
        for (key, Pending { identity, digest }) in waiting {
            let mut row = Encoder::new();
            encode_order(key, &mut row);
            identity.encode(&mut row);
            row.field(digest.as_bytes());
            pending.field(&row.into_bytes());
        }
        out.field(&pending.into_bytes());
        let mut claims = Encoder::new();
        for (claim, ClaimOwner { order, identity }) in taken {
            let mut row = Encoder::new();
            row.field(claim.0.as_bytes());
            encode_order(order, &mut row);
            identity.encode(&mut row);
            claims.field(&row.into_bytes());
        }
        out.field(&claims.into_bytes());
        match watermark {
            None => out.field(&[0]),
            Some(key) => {
                out.field(&[1]);
                encode_order(key, &mut out);
            }
        }
        Digest32::of("forl.native-decision.coordinator.provisional.v1", &out.into_bytes())
    }
}

fn encode_order(key: &OrderKey, out: &mut Encoder) {
    out.field(&key.0.0.to_le_bytes());
    out.field(&key.1.to_le_bytes());
    out.field(key.2.as_str().as_bytes());
    out.field(&key.3.to_le_bytes());
}
